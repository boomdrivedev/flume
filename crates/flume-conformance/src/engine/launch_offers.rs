//! What flume host does with each launch that the cloud's planning offers
//! in a drive's store (a-launch-is-offered-only-to-hosts-that-can-take-it,
//! flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room,
//! one-host-at-a-time-holds-a-launchs-numbered-lease): which offers are
//! open, the take of an offer the host can run, the decline of one it
//! cannot, naming the first thing it lacks, the place launched from the
//! first settled take of a lease, a launch from a won take refused, and a
//! place past its lease's expiry, which starts and submits nothing until
//! a renewal moves it, and a place whose lease is replaced, dropped. An
//! offer's decision reads its base as the host's copy holds it, with no
//! call to a remote (flumes-reads-start-no-git-process).

use super::base_places::{mend, train_naming};
use super::command_stages::{command_stage, params_of, the_move, update_of, UPDATE};
use super::kept_branches::record;
use super::kind_sources::{holds, host_locks};
use super::labels::{labelled_kinds, placed, running, shared, waiting};
use super::proposing_stages::{conclude_of, paper, study, ELABORATION};
use super::selected::{LAUNCH_OFFERED, PLACE_ENDED, PLACE_LAUNCHED, STAGE_STARTED};
use super::settling::deliver_fix;
use super::world::*;
use crate::seams::kinds::{entry, hash_of};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::{every_version_but, FakeAgent, FakeClaimStore, Plan, QUEUE_REMOTE};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launch offers: an_offer_past_its_expiry_is_left: an offer whose expiry is before the host's clock, of a repository the host keeps no clone of, is neither taken nor declined",
            cites: &["102"],
            run: an_offer_past_its_expiry_is_left,
        },
        Scenario {
            name: "launch offers: an_offer_another_host_took_is_left: an offer whose lease another host's settled take holds is neither taken nor declined",
            cites: &["102"],
            run: an_offer_another_host_took_is_left,
        },
        Scenario {
            name: "launch offers: only_the_newest_lease_is_open: of offers of one launch at leases 1 and 2, each live, the host takes lease 2 alone",
            cites: &["102"],
            run: only_the_newest_lease_is_open,
        },
        Scenario {
            name: "launch offers: a_host_takes_an_offer_it_can_run: an offer the host can run, decided twice while its commits wait to settle, is taken once under a new place's id, and no place is launched",
            cites: &["2", "102"],
            run: a_host_takes_an_offer_it_can_run,
        },
        Scenario {
            name: "launch offers: an_offers_decision_reads_the_copy: an offer of a clone whose merge queue lands its base and one of a clone binding no merge queue, decided three times, are each taken, with no read of a branch at origin or of a base where it lives now, each take's kinds read at its base as the host's copy holds it",
            cites: &["102", "126"],
            run: an_offers_decision_reads_the_copy,
        },
        Scenario {
            name: "launch offers: a_host_declines_naming_the_first_thing_it_lacks: offers of no clone, of a kind no lock records, naming an undeclared stream, into a full stream, and of no clone naming an undeclared stream are declined for their repository, kind, stream, room and repository",
            cites: &["4", "102"],
            run: a_host_declines_naming_the_first_thing_it_lacks,
        },
        Scenario {
            name: "launch offers: a_decline_says_each_cause_apart: each cause of a decline, a missing clone, kind, stream and room and each thing in the way of a host that has them, is declined for its nearest lack with words that open with the cause and say when flume looks again",
            cites: &["4", "102"],
            run: a_decline_says_each_cause_apart,
        },
        Scenario {
            name: "launch offers: a_kept_branch_taken_away_frees_its_offer: an offer declined for a kept branch is taken and launched under the same lease, with no new offer, once the branch is gone",
            cites: &["4", "102"],
            run: a_kept_branch_taken_away_frees_its_offer,
        },
        Scenario {
            name: "launch offers: a_stream_with_a_stage_waiting_has_no_room: an offer into a stream where a stage waits for room is declined for room",
            cites: &["4", "102"],
            run: a_stream_with_a_stage_waiting_has_no_room,
        },
        Scenario {
            name: "launch offers: a_kind_with_no_agent_waits_for_no_agents_room: an offer of a kind whose stages all run commands, and one of a base place, is taken and started on a host and into a stream whose agents fill their bounds and where a stage waits, and one of a kind that also has an agent's stage is declined for room",
            cites: &["4", "102"],
            run: a_kind_with_no_agent_waits_for_no_agents_room,
        },
        Scenario {
            name: "launch offers: a_declined_offer_is_taken_once_it_can_be: an offer declined for room is declined once while the stream stays full, and taken once its running agent ends",
            cites: &["4", "102"],
            run: a_declined_offer_is_taken_once_it_can_be,
        },
        Scenario {
            name: "launch offers: a_store_of_no_version_ten_is_given_no_decline: a store speaking every version but 10 is given no decline, and the host takes the offer it can run there",
            cites: &["102"],
            run: a_store_of_no_version_ten_is_given_no_decline,
        },
        Scenario {
            name: "launch offers: a_store_as_the_cloud_speaks_it_is_given_a_decline: a store speaking the versions flume-events lists, given an offer of a repository the host keeps no clone of and decided twice, holds one decline of its lease naming the host and repository, and no take",
            cites: &["102"],
            run: a_store_as_the_cloud_speaks_it_is_given_a_decline,
        },
        Scenario {
            name: "launch offers: the_first_settled_take_launches_its_place: the host's take, once settled, launches one place under the take's id and lease, which status gives",
            cites: &["2", "102"],
            run: the_first_settled_take_launches_its_place,
        },
        Scenario {
            name: "launch offers: an_agent_is_given_its_elaboration: the agent of a place whose offer names an elaboration is given that id in the variable of its claims' origin, and that of a place whose offer names none is given the place's own id, and each PlaceLaunched names what its offer named",
            cites: &["102"],
            run: an_agent_is_given_its_elaboration,
        },
        Scenario {
            name: "launch offers: an_offer_of_version_10_names_its_elaboration: a place launched from the settled take of an offer of version 10 that names an elaboration keeps it in status and in its PlaceLaunched, and one of an offer whose elaboration is null keeps none",
            cites: &["2", "102"],
            run: an_offer_of_version_10_names_its_elaboration,
        },
        Scenario {
            name: "launch offers: an_elaboration_goes_on_under_a_newer_lease: the launch of a place of elb-1 offered to its own host at lease 2 is taken by the same place, which nothing drops, its talk takes a message in its own session after flume host starts again, and its next event names lease 2; and one of no elaboration is dropped, and a new place launched",
            cites: &["102"],
            run: an_elaboration_goes_on_under_a_newer_lease,
        },
        Scenario {
            name: "launch offers: an_elaboration_goes_on_on_another_computer: a second launch of elb-1 offered to hst-two, while a@1 waits and the first place stands here, drops that place and withdraws nothing, and the place of the second launch is made on hst-two",
            cites: &["102"],
            run: an_elaboration_goes_on_on_another_computer,
        },
        Scenario {
            name: "launch offers: an_offer_of_another_computer_is_left: an offer that names another computer is neither taken nor declined, also where this host has no clone for it, and one that names this host is taken",
            cites: &["102"],
            run: an_offer_of_another_computer_is_left,
        },
        Scenario {
            name: "launch offers: the_first_of_two_settled_takes_launches_its_place: the host's take, settled before another host's take of the same lease, launches one place under the host's take's id",
            cites: &["2", "102"],
            run: the_first_of_two_settled_takes_launches_its_place,
        },
        Scenario {
            name: "launch offers: a_take_settled_second_launches_nothing: a take settled after another host's take of the same lease launches nothing, and the host commits nothing more for it",
            cites: &["2", "102"],
            run: a_take_settled_second_launches_nothing,
        },
        Scenario {
            name: "launch offers: a_take_settled_late_waits_for_its_renewal: a take settled past its lease's expiry launches nothing until a renewal at its number moves the expiry",
            cites: &["2", "102"],
            run: a_take_settled_late_waits_for_its_renewal,
        },
        Scenario {
            name: "launch offers: a_take_launches_once_across_a_restart: a settled take decided again after a restart launches its place once",
            cites: &["2", "102"],
            run: a_take_launches_once_across_a_restart,
        },
        Scenario {
            name: "launch offers: a_place_runs_the_offers_launch_under_its_lease: a place from a take of an offer of flume/fix@2 runs in the host's clone of acme/atlas, in the offer's drive, of its kind, name and brief, its launch and its code stage's start naming the lease",
            cites: &["2", "102"],
            run: a_place_runs_the_offers_launch_under_its_lease,
        },
        Scenario {
            name: "launch offers: a_place_from_an_offer_names_no_recipient: a place from a take is launched with no recipient where the environment, the terminal and the sources name none",
            cites: &["2", "4", "102"],
            run: a_place_from_an_offer_names_no_recipient,
        },
        Scenario {
            name: "launch offers: the_store_gives_every_writers_takes: planning's offer, another host's take and the host's own take settled after it are given in that order",
            cites: &["102"],
            run: the_store_gives_every_writers_takes,
        },
        Scenario {
            name: "launch offers: a_launch_refused_after_its_take_ends_refused: a take of an offer whose kind's source is gone before the take settles commits its place launched and ended refused under the lease, in the stream and at the priority the offer names, or in its drive's stream where it names none, and no place stands on the host",
            cites: &["2", "4", "102"],
            run: a_launch_refused_after_its_take_ends_refused,
        },
        Scenario {
            name: "launch offers: a_lease_is_declined_once_for_each_thing: a branch and a base that does not read, which come and go in turn, are declined once each, also after a restart, and so are a change of the name on the base and one that does not read",
            cites: &["102"],
            run: a_lease_is_declined_once_for_each_thing,
        },
        Scenario {
            name: "launch offers: a_failure_that_stays_is_declined: a merge queue that cannot be read is declined as blocked once it stood for ten minutes, once whatever its words, and the offer is taken under its lease once nothing is in the way",
            cites: &["4", "102"],
            run: a_failure_that_stays_is_declined,
        },
        Scenario {
            name: "launch offers: a_failure_that_went_stands_anew: a merge queue that reads for one look stands for ten minutes anew before it is declined",
            cites: &["4", "102"],
            run: a_failure_that_went_stands_anew,
        },
        Scenario {
            name: "launch offers: a_failure_stands_over_two_leases: a merge queue that cannot be read while the offer's lease runs out and planning offers its next one is declined at that one, ten minutes after it was first found",
            cites: &["4", "102"],
            run: a_failure_stands_over_two_leases,
        },
        Scenario {
            name: "launch offers: an_old_place_that_stays_is_declined: a newer lease that an older place with files not committed keeps waiting is declined as blocked after ten minutes, naming the file, and launched once it is gone",
            cites: &["52", "102"],
            run: an_old_place_that_stays_is_declined,
        },
        Scenario {
            name: "launch offers: while the merge queue cannot be read, an offer is neither taken nor declined and a settled take ends in nothing, each said once; once it reads, the take launches its one place",
            cites: &["4", "102"],
            run: an_offer_waits_for_the_merge_queue,
        },
        Scenario {
            name: "launch offers: while the fetcher refuses the head of its base, a settled take ends in nothing, said once, and launches its one place once the fetcher answers; a base that its remote lacks ends the take refused",
            cites: &["4", "102"],
            run: a_take_waits_for_the_fetcher,
        },
        Scenario {
            name: "launch offers: a take whose launch or refused end the drive refuses is left, and decided once the drive takes writes",
            cites: &["77"],
            run: a_take_that_the_drive_refuses_is_decided_later,
        },
        Scenario {
            name: "launch offers: a look that waited for another at a take launches nothing once the lease ran out meanwhile",
            cites: &["77"],
            run: a_lease_that_runs_out_while_a_look_waits,
        },
        Scenario {
            name: "launch offers: a_renewal_moves_the_leases_expiry: an offer at the place's lease's number with a later expiry lets its next stage start once the first expiry is past, and the host commits no renewal of its own",
            cites: &["102"],
            run: a_renewal_moves_the_leases_expiry,
        },
        Scenario {
            name: "launch offers: a_place_past_its_leases_expiry_starts_nothing: a place past its lease's expiry starts no next stage, and starts it once a renewal reaches the store, never ended",
            cites: &["102"],
            run: a_place_past_its_leases_expiry_starts_nothing,
        },
        Scenario {
            name: "launch offers: a_place_past_its_leases_expiry_submits_nothing: a place past its lease's expiry whose last stage delivered submits nothing, and submits once a renewal reaches the store",
            cites: &["102"],
            run: a_place_past_its_leases_expiry_submits_nothing,
        },
        Scenario {
            name: "launch offers: a submit names its place by the store's id, and its launch: the lease's by its number, a caller's by the id it gave, and none where it gave none",
            cites: &["102"],
            run: a_submit_names_its_place_and_its_launch,
        },
        Scenario {
            name: "launch offers: a_replaced_lease_drops_its_place: an offer of a place's launch at the next lease drops the place as a drop does, its end committed under its own lease before any take of the next",
            cites: &["102"],
            run: a_replaced_lease_drops_its_place,
        },
        Scenario {
            name: "launch offers: a newer lease goes on from the branch of an older place of its launch at its head, which the older place's end leaves",
            cites: &["52", "81"],
            run: a_newer_lease_goes_on_from_a_kept_branch,
        },
        Scenario {
            name: "launch offers: a newer lease of a base place whose branch the host's copy still names opens it anew only once the remote answers that the branch is gone",
            cites: &["102"],
            run: a_newer_lease_opens_a_branch_that_is_gone,
        },
        Scenario {
            name: "launch offers: a base place whose computer slept past its leases goes on with each landed unit in its branch, with a remote and without, and its half built unit goes on from its commits once no file that nobody committed holds it",
            cites: &["52", "102", "204"],
            run: a_base_place_goes_on_when_its_computer_is_back,
        },
        Scenario {
            name: "launch offers: another computer takes a base place up at its branch's head on the remote, declines one that lives on no remote, and the first one back closes no branch",
            cites: &["102", "204"],
            run: another_computer_takes_a_base_place_up,
        },
        Scenario {
            name: "launch offers: a newer lease waits while an older place of its launch stands with files not committed, says so in status, and is launched once they are gone",
            cites: &["52", "81"],
            run: a_newer_lease_waits_for_an_old_place_with_files,
        },
        Scenario {
            name: "launch offers: a second try of a planned work goes on from the branch that its first try left on this computer, at its head and with no head named, whether the first place ended or its computer slept",
            cites: &["52", "102"],
            run: a_second_try_goes_on_from_the_kept_branch,
        },
        Scenario {
            name: "launch offers: a second try whose first try ran on another computer starts from its base",
            cites: &["102"],
            run: a_second_try_with_no_kept_branch,
        },
        Scenario {
            name: "launch offers: a second try waits while the first one's place stands with files not committed, and goes on from its commit once they are gone",
            cites: &["52", "102"],
            run: a_second_try_waits_for_files,
        },
        Scenario {
            name: "launch offers: a branch that flume kept of other planned work moves aside with its commits and its record, and the launch starts from its base; one with no record of flume's is left and the offer declined",
            cites: &["52", "102"],
            run: a_branch_of_other_work_moves_aside,
        },
        Scenario {
            name: "launch offers: an offer that names no planned work takes up no kept branch of another launch and moves none, and is declined naming the branch",
            cites: &["52", "102"],
            run: an_offer_of_no_planned_work_moves_nothing,
        },
        Scenario {
            name: "launch offers: a branch that flume kept of a launch by hand, of an offer that names no planned work, or of another drive's planned work is never moved, and an offer of planned work under its name is declined naming the branch and its head",
            cites: &["52", "102"],
            run: a_branch_of_no_work_of_the_drive_is_never_moved,
        },
        Scenario {
            name: "launch offers: a second try whose branch is refused is taken and ends refused once, naming the branch, and moves nothing",
            cites: &["52", "102"],
            run: a_second_try_whose_branch_is_refused_ends_refused,
        },
        Scenario {
            name: "launch offers: a second try withdraws the submission that its first try left open and goes on from its branch, and starts nothing where that submission landed first",
            cites: &["52", "102"],
            run: a_second_try_beside_a_submission,
        },
        Scenario {
            name: "launch offers: an offer of version 9 past its expiry, and one whose work a later launch tries again, start nothing",
            cites: &["102"],
            run: an_offer_withdrawn_or_tried_again_starts_nothing,
        },
        Scenario {
            name: "launch offers: an offer that names a saved commit is declined as blocked, naming the commit, and begins nothing",
            cites: &["102"],
            run: an_offer_of_a_saved_commit_is_declined,
        },
        Scenario {
            name: "launch offers: An offer's priority and a role's: an offer at priority 4, taken and settled, launches its place at 4, which status gives from an offer",
            cites: &["56", "70"],
            run: an_offers_priority_from_the_offer,
        },
        Scenario {
            name: "launch offers: an_offers_parameters_reach_its_command: an offer of version 7 of a kind whose first stage runs `rollway planning find {{params}}` is taken and launched, and the command is given the path of a file with exactly the offer's parameters, which no event of flume's, held state, status or line of its log holds",
            cites: &["102", "223"],
            run: an_offers_parameters_reach_its_command,
        },
        Scenario {
            name: "launch offers: an_offer_of_version_7_with_null_parameters: one of a kind that asks for none launches its place with no parameters, and one of a kind whose command asks for them is declined for its kind, its words saying first that the kind is here and the launch brought no parameters",
            cites: &["102", "223"],
            run: an_offer_of_version_7_with_null_parameters,
        },
        Scenario {
            name: "launch offers: an_offer_from_before_the_start_is_taken_once: an offer of version 7 written ten minutes before flume host starts, its lease live, is taken and launched once, over three starts",
            cites: &["2", "102"],
            run: an_offer_from_before_the_start_is_taken_once,
        },
        Scenario {
            name: "launch offers: a_newer_try_keeps_the_drafts: a place that proposed a@1 is dropped since its launch is offered again at lease 2, and in another run since a later try of its work is offered, and flume withdraws nothing and the new place stands, a@1 waiting",
            cites: &["52", "102"],
            run: a_newer_try_keeps_the_drafts,
        },
    ]
}

/// The fake host's clock half an hour on: a lease planning offers now.
fn half_an_hour(world: &World) -> Seconds {
    world.host.now() + 30 * 60
}

/// Whether `place` is a place's id in flume's store: 32 hexadecimal
/// digits.
fn a_places_id(place: &str) -> bool {
    place.len() == 32 && place.chars().all(|digit| digit.is_ascii_hexdigit())
}

/// launch-offers' "An offer past its expiry".
fn an_offer_past_its_expiry_is_left(_: &()) -> Outcome {
    let world = World::new();
    let past = world.host.now() - 60;
    world.bring_offer(&Offer::new("launch-a", 1, past));
    world.decide_offers()?;
    ensure_eq!(world.takes(), vec![], "the takes");
    ensure_eq!(world.declines(), vec![], "the declines");
    Ok(())
}

/// launch-offers' "An offer a settled take holds".
fn an_offer_another_host_took_is_left(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    world.bring_take("launch-a", 1, theirs, OTHER_HOST);
    world.decide_offers()?;
    ensure_eq!(
        world.takes(),
        vec![(
            "launch-a".to_string(),
            1,
            theirs.to_string(),
            Some(OTHER_HOST.to_string())
        )],
        "the takes"
    );
    ensure_eq!(world.declines(), vec![], "the declines");
    Ok(())
}

/// launch-offers' "An offer at an older number".
fn only_the_newest_lease_is_open(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let live = half_an_hour(&world);
    world.bring_offer(&Offer::new("launch-a", 1, live));
    world.bring_offer(&Offer::new("launch-a", 2, live));
    world.decide_offers()?;
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, format!("the takes: {takes:?}"));
    ensure_eq!(takes[0].1, 2, "the lease taken");
    ensure_eq!(
        takes[0].3.as_deref(),
        Some(HOST_ID),
        "the host that took it"
    );
    Ok(())
}

/// launch-offers' "A take, and the same offer decided again".
fn a_host_takes_an_offer_it_can_run(_: &()) -> Outcome {
    let world = World::new();
    let store = world.offers_drive();
    world.keep_clone();
    store.hold_settling();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    let first = world.decide_offers()?;
    ensure_eq!(
        first.taken.len(),
        1,
        format!("the first decision: {first:?}")
    );
    let second = world.decide_offers()?;
    ensure!(
        second.taken.is_empty(),
        "the second decision took again: {second:?}"
    );
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, format!("the copy's takes: {takes:?}"));
    let (launch, lease, place, host) = &takes[0];
    ensure_eq!(
        (launch.as_str(), *lease, host.as_deref()),
        ("launch-a", 1, Some(HOST_ID)),
        "the take"
    );
    ensure!(
        a_places_id(place),
        "the take's place is no place's id: {place}"
    );
    ensure_eq!(store.unsettled().len(), 1, "the takes unsettled");
    ensure_eq!(store.places()?, vec![], "the places of the store");
    ensure!(
        world.store.places().is_empty(),
        "a place was launched from an unsettled take"
    );
    Ok(())
}

/// launch-offers' "A decision reads the copy": the clone of `acme/atlas`
/// binds the merge queue, which holds its `main` at a revision of the
/// copy's own, and the clone of `acme/plain` binds none, its copy holding
/// `origin/main` at a revision its own `main` lacks. Each offer's decision
/// reads its base there, and calls no remote
/// (flumes-reads-start-no-git-process).
fn an_offers_decision_reads_the_copy(_: &()) -> Outcome {
    const PLAIN: &str = "/plain";
    let world = World::new();
    let store = world.offers_drive();
    world.keep_clone();
    store.hold_settling();
    let landed = world.git.commit(REPOSITORY, "landed", &[]);
    world.queue.set_base(
        REPOSITORY,
        "main",
        BaseRevision::At {
            revision: landed.clone(),
        },
    );
    let own = world.git.init(PLAIN, "main");
    let fetched = world.git.commit(PLAIN, "fetched", &[]);
    world.git.set_origin(PLAIN, "main", &fetched);
    world.host.set_clone("acme/plain", Some(PLAIN));
    world.kinds.set_binding(
        PLAIN,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: None,
            claims: None,
        },
    );
    world.kinds.set_kinds(
        PLAIN,
        vec![kind(
            "research",
            false,
            vec![stage("work", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let calls = |world: &World| {
        world.fetcher.log.count("head") + world.fetcher.log.count("record_default_branch")
    };
    let before = calls(&world);
    world.bring_offer(&Offer::new("launch-landed", 1, half_an_hour(&world)));
    world.decide_offers()?;
    world.bring_offer(&offer(&world, "launch-plain", |offer| {
        offer.repository = "acme/plain".into();
        offer.kind = "research".into();
    }));
    world.decide_offers()?;
    world.decide_offers()?;
    let taken: Vec<(String, Option<String>)> = world
        .takes()
        .into_iter()
        .map(|(launch, _, _, host)| (launch, host))
        .collect();
    ensure_eq!(
        taken,
        vec![
            ("launch-landed".to_string(), Some(HOST_ID.to_string())),
            ("launch-plain".to_string(), Some(HOST_ID.to_string())),
        ],
        "the takes"
    );
    ensure_eq!(
        calls(&world) - before,
        0,
        "the calls to a remote of three decisions"
    );
    ensure!(
        world.history.log.count("origin_held") > 0,
        "the plain clone's base was not read from its copy"
    );
    for (repository, revision) in [(REPOSITORY, &landed), (PLAIN, &fetched)] {
        let read = world
            .kinds
            .log
            .of("read_kinds")
            .into_iter()
            .filter(|line| line.split(' ').nth(1) == Some(repository))
            .collect::<Vec<_>>();
        ensure!(!read.is_empty(), "no kinds of {repository} were read");
        ensure!(
            read.iter()
                .all(|line| line.ends_with(&format!(" {revision}"))),
            "the kinds of {repository} were read at {read:?}, not at {revision}, the base as the copy holds it (its own main {own})"
        );
    }
    Ok(())
}

/// The offer of `launch` at lease 1, live for half an hour, `change`d.
fn offer(world: &World, launch: &str, change: impl FnOnce(&mut Offer)) -> Offer {
    let mut offer = Offer::new(launch, 1, half_an_hour(world));
    change(&mut offer);
    offer
}

/// The world of the room's scenarios: the offered drive attached, the clone of `acme/atlas` kept, the repository's kinds
/// `build`, `deploy` and `research`, and the stream `work` bounded at one
/// agent.
fn with_work(world: &World) {
    world.keep_clone();
    labelled_kinds(world);
    shared(world, "work", Some(1), &[]);
}

/// An offer of the kind `research` into the stream `work`.
fn into_work(world: &World, launch: &str) -> Offer {
    offer(world, launch, |offer| {
        offer.kind = "research".into();
        offer.stream = Some("work".into());
    })
}

/// launch-offers' "Each lack".
fn a_host_declines_naming_the_first_thing_it_lacks(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    let busy = placed(&world, "work", "research", "busy", 0)?;
    ensure!(running(&world, &busy), "the stream's one agent runs not");
    let offers = [
        offer(&world, "launch-repository", |offer| {
            offer.repository = "acme/gone".into();
        }),
        offer(&world, "launch-kind", |offer| {
            offer.kind = "acme/review@1".into();
        }),
        offer(&world, "launch-stream", |offer| {
            offer.kind = "research".into();
            offer.stream = Some("nowhere".into());
        }),
        into_work(&world, "launch-room"),
        offer(&world, "launch-both", |offer| {
            offer.repository = "acme/gone".into();
            offer.stream = Some("nowhere".into());
        }),
    ];
    for offer in &offers {
        world.bring_offer(offer);
    }
    world.decide_offers()?;
    let declines = world.declines();
    let lacks: Vec<(&str, &str, &str)> = declines
        .iter()
        .map(|(launch, _, host, lack, _)| (launch.as_str(), host.as_str(), lack.as_str()))
        .collect();
    ensure_eq!(
        lacks,
        vec![
            ("launch-repository", HOST_ID, "repository"),
            ("launch-kind", HOST_ID, "kind"),
            ("launch-stream", HOST_ID, "stream"),
            ("launch-room", HOST_ID, "room"),
            ("launch-both", HOST_ID, "repository"),
        ],
        "the declines"
    );
    let kind = &declines[1].4;
    ensure!(
        kind.contains("acme/review@1") && kind.contains("lock"),
        "the kind's decline names not the lock: {kind}"
    );
    ensure!(
        declines[0].4.contains("acme/gone"),
        "the repository's decline names not the repository: {}",
        declines[0].4
    );
    ensure!(
        declines[2].4.contains("nowhere"),
        "the stream's decline names not the stream: {}",
        declines[2].4
    );
    ensure_eq!(world.takes(), vec![], "the takes");
    Ok(())
}

/// A cause of a decline: its name, what brings it about in a world that
/// keeps the clone, what the offer asks for, the lack that the decline
/// names, how its words open and what else they name.
type Declined = (
    &'static str,
    fn(&World) -> Outcome,
    fn(&mut Offer),
    &'static str,
    &'static str,
    &'static str,
);

/// launch-offers' "Each cause of a decline".
fn a_decline_says_each_cause_apart(_: &()) -> Outcome {
    let causes: [Declined; 14] = [
        (
            "no clone",
            |_| Ok(()),
            |offer| offer.repository = "acme/gone".into(),
            "repository",
            "this host keeps no clone of acme/gone",
            "acme/gone",
        ),
        (
            "a branch that flume kept",
            |world| kept_by_hand(world, None).map(drop),
            |_| {},
            "blocked",
            "a branch is in the way, and the repository is here",
            "fix/store-drives that flume kept",
        ),
        (
            "a branch that flume did not make",
            |world| {
                let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
                world.git.set_branch(REPOSITORY, "fix/store-drives", &main);
                Ok(())
            },
            |_| {},
            "blocked",
            "a branch is in the way, and the repository is here",
            "flume did not make it",
        ),
        (
            "a saved commit",
            |_| Ok(()),
            |offer| offer.saved = Some("5598233e9f0c2b3a5598233e9f0c2b3a5598233e".into()),
            "blocked",
            "its saved commit cannot be fetched, and the repository is here",
            "5598233e9f0c2b3a5598233e9f0c2b3a5598233e",
        ),
        (
            "a base that does not read",
            |world| {
                let reason = "no such base".into();
                let refused = BaseRevision::Refused { reason };
                world.queue.set_base(REPOSITORY, "main", refused);
                Ok(())
            },
            |_| {},
            "blocked",
            "its base cannot be used, and the repository is here",
            "no such base",
        ),
        (
            "a binding that does not read",
            |world| {
                world.kinds.unreadable_binding(REPOSITORY, "a bad table");
                Ok(())
            },
            |_| {},
            "blocked",
            "the repository's settings for flume cannot be used, and the repository is here",
            "a bad table",
        ),
        (
            "no such kind",
            |world| {
                holds(world, "acme", "/kinds/acme", &[("review", 1, '1')]);
                Ok(())
            },
            |offer| offer.kind = "acme/review@1".into(),
            "kind",
            "",
            "acme/review@1",
        ),
        (
            "a kind the settings do not take",
            |world| {
                let fix = KindNamed {
                    source: Some("flume".into()),
                    name: "fix".into(),
                    version: None,
                    spelled: "flume/fix".into(),
                };
                world.host.set_kinds_taken(KindsTaken::Except(vec![fix]));
                Ok(())
            },
            |_| {},
            "kind",
            "this computer's settings take",
            "no flume/fix",
        ),
        (
            "a change of the name on the base",
            |world| {
                let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
                let facts = ChangeFacts {
                    archived: true,
                    ..ChangeFacts::default()
                };
                world.change.set(REPOSITORY, &main, "store-drives", facts);
                Ok(())
            },
            |offer| offer.kind = "change".into(),
            "blocked",
            "a change of its name is in the way, and the kind is here",
            "already holds a change named store-drives",
        ),
        (
            "a name that makes no place",
            |_| Ok(()),
            |offer| offer.name = "store drives".into(),
            "kind",
            "its name cannot be used, whatever its kind",
            "the name store drives gives no valid branch",
        ),
        (
            "a hold",
            |_| Ok(()),
            |offer| offer.hold_submission = true,
            "kind",
            "it asks for a hold, which flume has for no kind",
            "work has no hold",
        ),
        (
            "no such stream",
            |_| Ok(()),
            |offer| offer.stream = Some("nowhere".into()),
            "stream",
            "",
            "nowhere",
        ),
        (
            "a full stream",
            |world| {
                with_work(world);
                placed(world, "work", "research", "busy", 0).map(drop)
            },
            |offer| {
                offer.kind = "research".into();
                offer.stream = Some("work".into());
            },
            "room",
            "",
            "the stream work runs its bound of 1 agents",
        ),
        (
            "a stage that waits before it",
            |world| {
                with_work(world);
                placed(world, "work", "research", "first", 0)?;
                placed(world, "work", "research", "second", 0).map(drop)
            },
            |offer| {
                offer.kind = "research".into();
                offer.stream = Some("work".into());
            },
            "room",
            "",
            "a stage waits for room in the stream work",
        ),
    ];
    for (cause, stands, asks, lack, opens, names) in causes {
        let world = World::new();
        world.keep_clone();
        stands(&world).map_err(|why| format!("{cause}: {why}"))?;
        world.bring_offer(&offer(&world, "launch-a", asks));
        let decided = world.decide_offers()?;
        let declines = world.declines();
        let [(_, 1, _, named, words)] = declines.as_slice() else {
            return Err(format!("{cause}: not declined once: {decided:?}"));
        };
        ensure_eq!(named.as_str(), lack, format!("{cause}: the lack"));
        ensure!(
            words.starts_with(opens) && words.contains(names),
            "{cause}: the decline's words: {words}"
        );
        ensure!(
            words.contains("looks again about every 60 seconds")
                && words.contains("with no new offer"),
            "{cause}: the words say not when flume looks again: {words}"
        );
        let logged = world.host.logged.calls();
        let line = logged.iter().find(|line| line.contains("declined lease 1"));
        let line = line.ok_or_else(|| format!("{cause}: no line of the decline"))?;
        // The line names a thing as lacking only where the host lacks it.
        let missing = opens.is_empty() || cause == "no clone";
        ensure_eq!(
            line.contains(&format!("lacking its {lack}")),
            missing,
            format!("{cause}: the log's line: {line}")
        );
    }
    Ok(())
}

/// launch-offers' "A kept branch taken away".
fn a_kept_branch_taken_away_frees_its_offer(_: &()) -> Outcome {
    let branch = "fix/store-drives";
    let world = World::new();
    world.keep_clone();
    kept_by_hand(&world, None)?;
    world.bring_offer(&try_of(&world, "launch-b", "work-2"));
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 0, "launched over the branch");
    ensure_eq!(world.declines().len(), 1, "the declines");
    ensure!(
        matches!(left.as_slice(), [why] if why.starts_with("a branch is in the way")),
        "why it waits: {left:?}"
    );
    let logged = world.host.logged.calls();
    let said = logged
        .iter()
        .filter(|line| line.contains("left for a later look, about every 60 seconds"));
    ensure_eq!(said.count(), 1, "the lines that say when it is looked at");

    world.git.delete_branch(REPOSITORY, branch);
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 1, format!("the places, left {left:?}"));
    ensure_eq!(world.declines().len(), 1, "the declines at the end");
    let takes = world.takes();
    ensure!(
        matches!(takes.as_slice(), [(launch, 1, _, _)] if launch == "launch-b"),
        "the takes: {takes:?}"
    );
    let main = world.git.branch_head(REPOSITORY, "main");
    let now = world.git.branch_head(REPOSITORY, branch);
    ensure_eq!(now, main, "the new branch");
    Ok(())
}

/// launch-offers' "A stream with a stage waiting".
fn a_stream_with_a_stage_waiting_has_no_room(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    let first = placed(&world, "work", "research", "first", 0)?;
    let second = placed(&world, "work", "research", "second", 0)?;
    ensure!(running(&world, &first), "the first place runs not");
    ensure!(waiting(&world, &second), "the second place waits not");
    world.bring_offer(&into_work(&world, "launch-a"));
    world.decide_offers()?;
    let lacks: Vec<String> = world
        .declines()
        .into_iter()
        .map(|(_, _, _, lack, _)| lack)
        .collect();
    ensure_eq!(lacks, vec!["room".to_string()], "the declines' lacks");
    Ok(())
}

/// The kind `deliver` of one stage, `main.put`, which runs a command: it has
/// no agent and lands nothing.
pub(super) fn deliver() -> Kind {
    const DELIVER: &str = r#"[kinds.deliver]
title = "A delivery"

[kinds.deliver.regions.main]
initial = "put"

[kinds.deliver.regions.main.states.put]
machine = "command"
transitions = [
  { when = { ev = "stage.exit", is = 0 }, to = "done" },
  { when = { final = "failed" }, to = "failed" },
]

[kinds.deliver.regions.main.states.done]
final = true

[kinds.deliver.regions.main.states.failed]
final = true
"#;
    let put = command_stage(CommandProgram::Named("deliver".into()), &["--yes"], None);
    chart_kind("deliver", DELIVER, vec![("main.put", put)])
}

/// launch-offers' "A kind with no agent on a full host".
fn a_kind_with_no_agent_waits_for_no_agents_room(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    world.host.set_bound(Some(1));
    let mut kinds = vec![deliver(), finding(), train_naming("mend", None), mend()];
    let work = stage("work", Some(Deliverable::Commits), "{{brief}}");
    kinds.push(kind("research", false, vec![work]));
    world.kinds.set_kinds(REPOSITORY, kinds);
    let first = placed(&world, "work", "research", "first", 0)?;
    let second = placed(&world, "work", "research", "second", 0)?;
    ensure!(running(&world, &first), "the first place runs not");
    ensure!(waiting(&world, &second), "the second place waits not");
    let agents = world.terminal.log.count("open");
    for (lease, kind) in [
        ("launch-deliver", "deliver"),
        ("launch-train", "train"),
        ("launch-update", "update"),
    ] {
        world.bring_offer(&offer(&world, lease, |offer| {
            offer.kind = kind.into();
            offer.name = "spring".into();
            offer.stream = Some("work".into());
            offer.parameters = (kind == "update").then(|| "{}".into());
        }));
    }
    world.decide_offers()?;
    world.decide_offers()?;
    let lacks: Vec<(String, String)> = world
        .declines()
        .into_iter()
        .map(|(launch, _, _, lack, _)| (launch, lack))
        .collect();
    ensure_eq!(
        lacks,
        vec![("launch-update".to_string(), "room".to_string())],
        "the declines"
    );
    let mut takes: Vec<String> = world.takes().into_iter().map(|take| take.0).collect();
    takes.sort();
    ensure_eq!(takes, ["launch-deliver", "launch-train"], "the takes");
    world.engine().settle(None);
    ensure_eq!(world.terminal.log.count("run"), 1, "commands run");
    ensure_eq!(world.terminal.log.count("open"), agents, "agents opened");
    ensure!(waiting(&world, &second), "the waiting stage waits no more");
    Ok(())
}

/// launch-offers' "The same thing, then room".
fn a_declined_offer_is_taken_once_it_can_be(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    placed(&world, "work", "research", "busy", 0)?;
    world.bring_offer(&into_work(&world, "launch-a"));
    world.decide_offers()?;
    world.decide_offers()?;
    let lacks: Vec<String> = world
        .declines()
        .into_iter()
        .map(|(_, _, _, lack, _)| lack)
        .collect();
    ensure_eq!(lacks, vec!["room".to_string()], "the declines' lacks");
    ensure_eq!(world.takes(), vec![], "the takes while the stream is full");
    world
        .terminal
        .kill(&World::identity("research", "busy", "work", 1));
    world.engine().settle(None);
    let decided = world.decide_offers()?;
    ensure_eq!(decided.taken.len(), 1, format!("the decision: {decided:?}"));
    ensure_eq!(world.declines().len(), 1, "the declines");
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, "the takes");
    ensure_eq!(takes[0].3.as_deref(), Some(HOST_ID), "the take's host");
    Ok(())
}

/// drive-stores' "A store of every version but 10".
fn a_store_of_no_version_ten_is_given_no_decline(_: &()) -> Outcome {
    let world = World::new();
    world.offers_drive().speak(&every_version_but(DECLINES));
    world.keep_clone();
    world.bring_offer(&offer(&world, "launch-gone", |offer| {
        offer.repository = "acme/gone".into();
    }));
    world.bring_offer(&offer(&world, "launch-kept", |_| {}));
    let decided = world.decide_offers()?;
    ensure_eq!(world.declines(), vec![], "the declines");
    ensure!(decided.declined.is_empty(), "declined: {decided:?}");
    let takes: Vec<(String, Option<String>)> = world
        .takes()
        .into_iter()
        .map(|(launch, _, _, host)| (launch, host))
        .collect();
    ensure_eq!(
        takes,
        vec![("launch-kept".to_string(), Some(HOST_ID.to_string()))],
        "the takes"
    );
    Ok(())
}

/// drive-stores' "A store of the versions the cloud speaks": the offered
/// drive's store, given no versions, speaks those flume-events lists, so it
/// is given the host's decline of an offer it cannot take, once for its
/// lack (a-host-declines-an-offer-once-for-each-lack-it-names,
/// each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
fn a_store_as_the_cloud_speaks_it_is_given_a_decline(_: &()) -> Outcome {
    let world = World::new();
    let store = world.offers_drive();
    for version in VERSIONS {
        ensure!(
            store.speaks(*version),
            "the store does not speak version {version}"
        );
    }
    world.bring_offer(&offer(&world, "launch-gone", |offer| {
        offer.repository = "acme/gone".into();
    }));
    world.decide_offers()?;
    world.decide_offers()?;
    let declines = world.declines();
    let lacks: Vec<(&str, i64, &str, &str)> = declines
        .iter()
        .map(|(launch, lease, host, lack, _)| {
            (launch.as_str(), *lease, host.as_str(), lack.as_str())
        })
        .collect();
    ensure_eq!(
        lacks,
        vec![("launch-gone", 1, HOST_ID, "repository")],
        "the declines"
    );
    ensure!(
        declines[0].4.contains("acme/gone"),
        "the decline names not the repository: {}",
        declines[0].4
    );
    ensure_eq!(world.takes(), vec![], "the takes");
    Ok(())
}

/// The places' launches that the offered drive's store holds.
fn launches(world: &World) -> Vec<Event> {
    world
        .offers_drive()
        .events()
        .into_iter()
        .filter(|event| event.name() == PLACE_LAUNCHED)
        .collect()
}

/// The launch and the number of the lease that an event names, by the names
/// that its version gives them.
fn lease_of(event: &Event) -> (Option<String>, Option<i64>) {
    let args = event.args();
    let (launch, number) = match event.name().starts_with("v10.") {
        true => (&args["launch_id"], &args["lease_number"]),
        false => (&args["lease"]["launch"], &args["lease"]["number"]),
    };
    (launch.as_str().map(str::to_string), number.as_i64())
}

/// The lease `number` of `launch`.
fn named_lease(launch: &str, number: i64) -> (Option<String>, Option<i64>) {
    (Some(launch.to_string()), Some(number))
}

/// The host's take of the offer of `launch-a` at lease 1, live for half an
/// hour, settled once taken: the take's place.
fn settled_take(world: &World) -> Result<String, String> {
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(world)));
    world.decide_offers()?;
    store.settle();
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, format!("the takes: {takes:?}"));
    Ok(takes[0].2.clone())
}

fn an_offers_priority_from_the_offer(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&offer(&world, "launch-a", |offer| offer.priority = 4));
    world.decide_offers()?;
    store.settle();
    world.decide_offers()?;
    let status = world.status(&World::id("fix", "store-drives"))?;
    ensure_eq!(
        (status.priority, status.priority_from),
        (
            4,
            PriorityHeld {
                from: PriorityFrom::Offer,
                control: None,
            }
        ),
        "the offer's place's priority and its source"
    );
    Ok(())
}

/// launch-offers' "The first settled take".
fn the_first_settled_take_launches_its_place(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let place = settled_take(&world)?;
    ensure!(
        launches(&world).is_empty(),
        "a place launched before its take settled"
    );
    let decided = world.decide_offers()?;
    ensure_eq!(decided.launched, vec![place.clone()], "the places launched");
    let launched = launches(&world);
    ensure_eq!(launched.len(), 1, "the launches");
    ensure_eq!(
        launched[0].place(),
        Some(place.as_str()),
        "the launch's place"
    );
    ensure_eq!(
        lease_of(&launched[0]),
        named_lease("launch-a", 1),
        "the launch's lease"
    );
    let status = world.status(&World::id("fix", "store-drives"))?;
    ensure_eq!(
        status.store_id.as_deref(),
        Some(place.as_str()),
        "status's place"
    );
    ensure_eq!(status.drive.as_str(), OFFERED_DRIVE, "status's drive");
    Ok(())
}

/// launch-offers' "The first of two settled takes": the host starts a
/// place on the take its copy reads first, though another host's take of
/// the same lease follows it
/// (a-lease-goes-to-the-first-take-in-the-stores-order).
fn the_first_of_two_settled_takes_launches_its_place(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let place = settled_take(&world)?;
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    world.bring_take("launch-a", 1, theirs, OTHER_HOST);
    let store = world.offers_drive();
    let offers = store.offers()?;
    let takes: Vec<Option<String>> = offers[0]
        .number(1)
        .map(|lease| lease.takes.iter().map(|take| take.host.clone()).collect())
        .unwrap_or_default();
    ensure_eq!(
        takes,
        vec![Some(HOST_ID.to_string()), Some(OTHER_HOST.to_string())],
        "the settled order's takes"
    );
    let decided = world.decide_offers()?;
    ensure_eq!(decided.launched, vec![place.clone()], "the places launched");
    let launched = launches(&world);
    ensure_eq!(launched.len(), 1, "the launches");
    ensure_eq!(
        launched[0].place(),
        Some(place.as_str()),
        "the launch's place"
    );
    Ok(())
}

/// launch-offers' "Another host's take settled first".
fn a_take_settled_second_launches_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    world.decide_offers()?;
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    world.bring_take("launch-a", 1, theirs, OTHER_HOST);
    store.settle();
    let held = store.events().len();
    let decided = world.decide_offers()?;
    let offers = store.offers()?;
    let hosts: Vec<Option<String>> = offers[0]
        .number(1)
        .map(|lease| lease.takes.iter().map(|take| take.host.clone()).collect())
        .unwrap_or_default();
    ensure_eq!(
        hosts,
        vec![Some(OTHER_HOST.to_string()), Some(HOST_ID.to_string())],
        "the settled order's takes"
    );
    ensure!(decided.launched.is_empty(), "launched: {decided:?}");
    ensure!(launches(&world).is_empty(), "a place was launched");
    ensure!(
        world.store.places().is_empty(),
        "a place stands on the host"
    );
    ensure_eq!(store.events().len(), held, "the events of the store");
    Ok(())
}

/// launch-offers' "A take settled after its lease's expiry".
fn a_take_settled_late_waits_for_its_renewal(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let store = world.offers_drive();
    store.hold_settling();
    let soon = world.host.now() + 60;
    world.bring_offer(&Offer::new("launch-a", 1, soon));
    world.decide_offers()?;
    world.host.advance(120);
    store.settle();
    let late = world.decide_offers()?;
    ensure!(
        late.launched.is_empty(),
        "launched past the expiry: {late:?}"
    );
    ensure!(
        launches(&world).is_empty(),
        "a place was launched past the expiry"
    );
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    let renewed = world.decide_offers()?;
    ensure_eq!(
        renewed.launched.len(),
        1,
        format!("the renewed decision: {renewed:?}")
    );
    ensure_eq!(launches(&world).len(), 1, "the launches");
    Ok(())
}

/// launch-offers' "A restart between the take and the launch".
fn a_take_launches_once_across_a_restart(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let place = settled_take(&world)?;
    world.decide_offers()?;
    world.restart();
    let again = world.decide_offers()?;
    ensure!(again.launched.is_empty(), "launched again: {again:?}");
    let launched = launches(&world);
    ensure_eq!(launched.len(), 1, "the launches");
    ensure_eq!(
        launched[0].place(),
        Some(place.as_str()),
        "the launch's place"
    );
    Ok(())
}

/// launch-offers' "The offer's launch", and launching's "An offer's
/// repository".
fn a_place_runs_the_offers_launch_under_its_lease(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    world.keep_clone();
    let store = world.offers_drive();
    store.hold_settling();
    let brief = "Give each drive its store.";
    world.bring_offer(&Offer {
        kind: "flume/fix@2".into(),
        brief: brief.into(),
        ..Offer::new("launch-a", 1, half_an_hour(&world))
    });
    world.decide_offers()?;
    store.settle();
    world.decide_offers()?;
    let id = World::id("fix", "store-drives");
    let status = world.status(&id)?;
    ensure_eq!(
        status.repository.as_str(),
        REPOSITORY,
        "the place's repository"
    );
    ensure_eq!(
        status.identity.as_deref(),
        Some("flume/fix@2"),
        "the place's kind"
    );
    ensure_eq!(status.name.as_str(), "store-drives", "the place's name");
    ensure_eq!(status.drive.as_str(), OFFERED_DRIVE, "the place's drive");
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        held.place.brief.as_deref(),
        Some(brief),
        "the place's brief"
    );
    ensure_eq!(
        world.stage_state(&id, "code").map(StageState::running),
        Some(true),
        "the code stage runs"
    );
    let named = named_lease("launch-a", 1);
    let events = store.events();
    for name in [PLACE_LAUNCHED, STAGE_STARTED] {
        let event = events
            .iter()
            .find(|event| event.name() == name)
            .ok_or(format!("the store holds no {name}"))?;
        ensure_eq!(lease_of(event), named, format!("{name}'s lease"));
    }
    Ok(())
}

/// launch-offers' "No recipient", and launching's "A launch from an
/// offer".
fn a_place_from_an_offer_names_no_recipient(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_recipient(None);
    world.keep_clone();
    settled_take(&world)?;
    let decided = world.decide_offers()?;
    ensure_eq!(
        decided.launched.len(),
        1,
        format!("the decision: {decided:?}")
    );
    let status = world.status(&World::id("fix", "store-drives"))?;
    ensure_eq!(
        status.recipients,
        Vec::<String>::new(),
        "the place's recipients"
    );
    ensure_eq!(
        status.recipients_from,
        None,
        "where its recipients came from"
    );
    Ok(())
}

/// launch-offers' "Another computer's offer, and this one's".
fn an_offer_of_another_computer_is_left(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let named = |launch: &str, host: &str, repository: &str| {
        world.bring_offer(&offer(&world, launch, |offer| {
            offer.elaboration = Some(Some(ELABORATION.into()));
            offer.host = Some(host.into());
            offer.repository = repository.into();
            offer.name = launch.into();
        }));
    };
    named("launch-theirs", OTHER_HOST, "acme/atlas");
    named("launch-gone", OTHER_HOST, "acme/gone");
    named("launch-ours", HOST_ID, "acme/atlas");
    let decided = world.decide_offers()?;
    ensure!(decided.left.is_empty(), "left: {:?}", decided.left);
    ensure_eq!(world.declines(), vec![], "the declines");
    let takes: Vec<String> = world.takes().into_iter().map(|take| take.0).collect();
    ensure_eq!(takes, vec!["launch-ours".to_string()], "the takes");
    Ok(())
}

/// The world where the host took and launched an offer of version 10 that
/// names `elaboration`, with that place, begun.
fn offered_for(elaboration: Option<&str>) -> Result<(World, PlaceId), String> {
    let world = World::new();
    world.keep_clone();
    world.bind_claims();
    world.bring_offer(&offer(&world, "launch-a", |offer| {
        offer.elaboration = Some(elaboration.map(str::to_string));
    }));
    world.decide_offers()?;
    world.decide_offers()?;
    let id = World::id("fix", "store-drives");
    world.settle(&id);
    Ok((world, id))
}

/// The elaboration that each `PlaceLaunched` names.
fn launched_for(world: &World) -> Vec<Option<String>> {
    let launches = launches(world);
    let named = launches.iter().map(Event::args);
    named
        .map(|args| args["elaboration"].as_str().map(str::to_string))
        .collect()
}

/// launch-offers' "An offer of an elaboration".
fn an_offer_of_version_10_names_its_elaboration(_: &()) -> Outcome {
    for elaboration in [Some(ELABORATION), None] {
        let (world, id) = offered_for(elaboration)?;
        let named = elaboration.map(str::to_string);
        ensure_eq!(
            world.status(&id)?.elaboration.map(|of| of.id),
            named.clone(),
            "the elaboration that status gives"
        );
        ensure_eq!(
            launched_for(&world),
            vec![named],
            "the elaboration that PlaceLaunched names"
        );
    }
    Ok(())
}

/// The offer of `study--cache` of the elaboration `elaboration`.
pub(crate) fn study_offered(world: &World, launch: &str, elaboration: Option<&str>) -> Offer {
    world.keep_clone();
    world.bind_claims();
    let mut kind = study();
    kind.stages[1].hibernates = true;
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    offer(world, launch, |offer| {
        offer.kind = "study".into();
        offer.name = "cache".into();
        offer.elaboration = Some(elaboration.map(str::to_string));
    })
}

/// The place of [`study_offered`], its talk `conclude` begun.
pub(crate) fn study_concluding(world: &World, offer: &Offer) -> Result<PlaceId, String> {
    world.agent.set_session(&conclude_of(1), "s-1");
    let carried = Carry::Yes {
        session: "s-1".into(),
    };
    world.agent.carry_to(FakeAgent::LOGIN, carried);
    let id = launched_from(world, offer)?;
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    let talk = world.stage_state(&id, "conclude");
    ensure_eq!(talk, Some(StageState::Begun), "conclude");
    Ok(id)
}

/// launch-offers' "Back after a weekend" and "A place of no elaboration".
fn an_elaboration_goes_on_under_a_newer_lease(_: &()) -> Outcome {
    let world = World::new();
    let first = study_offered(&world, "launch-a", Some(ELABORATION));
    let id = study_concluding(&world, &first)?;
    let place = world.status(&id)?.store_id.ok_or("no store id")?;
    if let Some(why) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {why}"));
    }
    world.host.advance(2 * 24 * 60 * 60);
    granted_again(&world, &first);
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 0, format!("the places launched, left {left:?}"));
    let took = |world: &World| -> Vec<(i64, String)> {
        let takes = world.takes().into_iter();
        takes.map(|(_, lease, place, _)| (lease, place)).collect()
    };
    let both = vec![(1, place.clone()), (2, place.clone())];
    ensure_eq!(took(&world), both, "the takes");
    world.restart();
    let written = world.offers_drive().events().len();
    world.message(&id, "ops", "go on")?;
    let resumed = Identity {
        resume: 1,
        ..conclude_of(1)
    };
    ensure!(
        world.terminal.opened(&resumed).is_some(),
        "the talk's session was not resumed"
    );
    let events = world.offers_drive().events();
    let mut later = events[written..]
        .iter()
        .filter(|event| event.place() == Some(place.as_str()))
        .peekable();
    ensure!(later.peek().is_some(), "the place wrote nothing");
    for event in later {
        ensure_eq!(event.args()["lease_number"], 2, event.name());
    }
    ensure_eq!(world.place.log.count("remove"), 0, "the removals");

    let world = World::new();
    let first = study_offered(&world, "launch-a", None);
    let id = study_concluding(&world, &first)?;
    let place = world.status(&id)?.store_id;
    granted_again(&world, &first);
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 1, format!("the places launched, left {left:?}"));
    ensure!(world.status(&id)?.store_id != place, "the old place stands");
    Ok(())
}

/// The agent of the place's talk `conclude` asks `question`, and its caller
/// answers it with `answer`.
pub(crate) fn asked_and_answered(
    world: &World,
    id: &PlaceId,
    question: &str,
    answer: &str,
) -> Outcome {
    let start = super::proposing_stages::stage_of(world, id, "conclude")?;
    let start = start.start.ok_or("conclude has no start")?;
    let (identity, kind) = (start.identity.to_string(), StopKind::NeedsAnswer);
    let asked = world
        .engine
        .needs(&identity, &start.secret.0, question, kind);
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    world.settle(id);
    let answered = world.engine().retry(
        id,
        flume_core::Retry::Stage("conclude".into()),
        Some(answer.into()),
        false,
    );
    ensure!(answered.refusal().is_none(), "the answer: {answered:?}");
    world.settle(id);
    Ok(())
}

/// launch-offers' "Another computer".
fn an_elaboration_goes_on_on_another_computer(_: &()) -> Outcome {
    let two = "hst-22222222222222222222222222222222";
    let world = World::new();
    let first = study_offered(&world, "launch-a", Some(ELABORATION));
    let id = study_concluding(&world, &first)?;
    asked_and_answered(&world, &id, "Which of the two?", "the first")?;
    let waits = FakeClaimStore::waiting(&["a@1"]);
    let (origin, drive) = (ELABORATION, OFFERED_DRIVE);
    world.claim_store.answer(origin, waits.clone());
    let mut second = study_offered(&world, "launch-b", Some(ELABORATION));
    second.host = Some(two.into());
    world.bring_offer(&second);
    let decided = world.decide_offers()?;
    ensure_eq!(decided.dropped.len(), 1, format!("the drops: {decided:?}"));
    ensure!(
        !world.takes().iter().any(|take| take.0 == "launch-b"),
        "this host took the other's launch"
    );
    ensure_eq!(world.claim_store.log.count("withdraw"), 0, "withdrawn");
    ensure_eq!(
        world.claim_store.round(origin, None, drive),
        waits,
        "what waits"
    );

    // Each fake host draws the same ids, so this one draws some first.
    let other = World::new();
    other.begun("notes", Some(Deliverable::Commits), "one")?;
    study_offered(&other, "launch-b", Some(ELABORATION));
    other.claim_store.answer(origin, waits.clone());
    let store = other.offers_drive();
    store.commit_as_another_host(&world.offers_drive().events());
    let mut left = vec![];
    for _ in 0..2 {
        let decided = other.engine().decide_offers(drive, two)?;
        left.push(format!("{decided:?}"));
        store.settle();
    }
    let held = other.held(&World::id("study", "cache"));
    let held = held.ok_or_else(|| format!("no place on the second computer: {left:?}"))?;
    ensure_eq!(held.phase, Phase::Live, "its phase");
    ensure_eq!(
        held.place.elaboration.as_deref(),
        Some(ELABORATION),
        "its elaboration"
    );
    let brief = held.place.brief.ok_or("the place has no brief")?;
    for part in [
        first.brief.as_str(),
        "Which of the two?",
        "answered: the first",
        "a@1",
    ] {
        ensure!(brief.contains(part), "the brief lacks {part:?}: {brief}");
    }
    Ok(())
}

/// start-integrity's "An elaboration's agent, and another's".
fn an_agent_is_given_its_elaboration(_: &()) -> Outcome {
    for elaboration in [Some(ELABORATION), None] {
        let (world, id) = offered_for(elaboration)?;
        let own = world.status(&id)?.store_id.ok_or("no store_id")?;
        let identity = World::identity("fix", "store-drives", "code", 1);
        let (command, _) = world.terminal.opened(&identity).ok_or("no agent opened")?;
        ensure_eq!(
            command.env.get(flume_fakes::CLAIMS_VARIABLE).cloned(),
            Some(elaboration.map_or(own, str::to_string)),
            "the variable of its claims' origin"
        );
        ensure_eq!(
            launched_for(&world),
            vec![elaboration.map(str::to_string)],
            "the elaboration that PlaceLaunched names"
        );
    }
    Ok(())
}

/// drive-stores' "Another host's take beside the host's own".
fn the_store_gives_every_writers_takes(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    world.decide_offers()?;
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    world.bring_take("launch-a", 1, theirs, OTHER_HOST);
    store.settle();
    let offers = store.offers()?;
    ensure_eq!(offers.len(), 1, "the launches offered");
    let takes: Vec<Option<String>> = offers[0]
        .number(1)
        .map(|lease| lease.takes.iter().map(|take| take.host.clone()).collect())
        .unwrap_or_default();
    ensure_eq!(
        takes,
        vec![Some(OTHER_HOST.to_string()), Some(HOST_ID.to_string())],
        "the lease's takes"
    );
    Ok(())
}

/// The reason and the words of each decline that the offered drive's store
/// holds, in order.
fn told(world: &World) -> Vec<(String, String)> {
    let declines = world.declines().into_iter();
    declines
        .map(|(_, _, _, reason, words)| (reason, words))
        .collect()
}

/// launch-offers' "Two things in turn".
fn a_lease_is_declined_once_for_each_thing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    kept_by_hand(&world, None)?;
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    for (round, why) in ["no such base", "another error"].into_iter().enumerate() {
        let revision = main.clone();
        world
            .queue
            .set_base(REPOSITORY, "main", BaseRevision::At { revision });
        world.decide_offers()?;
        let reason = why.into();
        world
            .queue
            .set_base(REPOSITORY, "main", BaseRevision::Refused { reason });
        world.decide_offers()?;
        if round == 0 {
            world.restart();
        }
    }
    let declines = told(&world);
    ensure!(
        matches!(declines.as_slice(), [(first, branch), (second, base)]
            if first == "blocked" && branch.starts_with("a branch is in the way")
                && second == "blocked" && base.starts_with("its base cannot be used")),
        "the declines: {declines:?}"
    );

    let world = World::new();
    world.keep_clone();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let facts = ChangeFacts {
        archived: true,
        ..ChangeFacts::default()
    };
    world.change.set(REPOSITORY, &main, "store-drives", facts);
    world.bring_offer(&offer(&world, "launch-a", |offer| {
        offer.kind = "change".into();
    }));
    world.decide_offers()?;
    world.change.unreadable(REPOSITORY);
    world.decide_offers()?;
    world.decide_offers()?;
    let declines = told(&world);
    ensure!(
        matches!(declines.as_slice(), [(_, held), (_, unread)]
            if held.starts_with("a change of its name is in the way")
                && unread.starts_with("a change of its name could not be read")),
        "the declines of a change: {declines:?}"
    );
    Ok(())
}

/// Looks at the offers now and each minute after, `count` times in all, and
/// leaves the clock a minute past the last look: the count of the declines
/// that the store then holds.
fn each_minute(world: &World, count: usize) -> Result<usize, String> {
    for _ in 0..count {
        let decided = world.decide_offers()?;
        world.offers_drive().settle();
        ensure!(decided.taken.is_empty(), "taken: {decided:?}");
        world.host.advance(60);
    }
    Ok(world.declines().len())
}

/// An offer of a fix into the stream `work`, whose one agent runs, at a lease
/// of two hours.
fn into_full_work(world: &World) -> Outcome {
    with_work(world);
    placed(world, "work", "research", "busy", 0)?;
    world.bring_offer(&offer(world, "launch-a", |offer| {
        offer.stream = Some("work".into());
        offer.expires_at += 90 * 60;
    }));
    Ok(())
}

/// launch-offers' "A merge queue that stays away".
fn a_failure_that_stays_is_declined(_: &()) -> Outcome {
    let world = World::new();
    into_full_work(&world)?;
    world.queue.unreadable("the merge queue is away");
    ensure_eq!(each_minute(&world, 10)?, 0, "the declines before");
    ensure_eq!(each_minute(&world, 1)?, 1, "the declines at ten minutes");
    let (reason, words) = told(&world).remove(0);
    ensure_eq!(reason, "blocked", "the reason");
    ensure!(
        words.starts_with("its merge queue could not be read")
            && words.contains("the merge queue is away"),
        "the words: {words}"
    );
    world.queue.unreadable("another error");
    ensure_eq!(each_minute(&world, 3)?, 1, "the declines in other words");

    // The stream is full once the queue reads, which is another thing.
    world.queue.readable();
    ensure_eq!(each_minute(&world, 2)?, 2, "the declines with no room");
    ensure_eq!(told(&world)[1].0, "room", "the second reason");
    world.queue.unreadable("the merge queue is away");
    ensure_eq!(each_minute(&world, 12)?, 2, "the declines once it is back");

    world.queue.readable();
    let busy = World::identity("research", "busy", "work", 1);
    world.terminal.kill(&busy);
    world.engine().settle(None);
    let decided = world.decide_offers()?;
    ensure_eq!(decided.taken.len(), 1, format!("the takes: {decided:?}"));
    ensure_eq!(world.declines().len(), 2, "the declines at the end");
    Ok(())
}

/// launch-offers' "A merge queue that read in between".
fn a_failure_that_went_stands_anew(_: &()) -> Outcome {
    let world = World::new();
    into_full_work(&world)?;
    world.queue.unreadable("the merge queue is away");
    ensure_eq!(each_minute(&world, 9)?, 0, "the declines before");
    world.queue.readable();
    ensure_eq!(each_minute(&world, 1)?, 1, "the declines for room");
    world.queue.unreadable("the merge queue is away");
    ensure_eq!(each_minute(&world, 10)?, 1, "the declines while it is new");
    ensure_eq!(each_minute(&world, 1)?, 2, "the declines at ten minutes");
    Ok(())
}

/// launch-offers' "A failure over two leases".
fn a_failure_stands_over_two_leases(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.queue.unreadable("the merge queue is away");
    let first = Offer::new("launch-a", 1, world.host.now() + 5 * 60);
    world.bring_offer(&first);
    ensure_eq!(each_minute(&world, 7)?, 0, "the declines of lease 1");
    granted_again(&world, &first);
    ensure_eq!(each_minute(&world, 3)?, 0, "the declines before");
    ensure_eq!(each_minute(&world, 1)?, 1, "the declines at ten minutes");
    ensure_eq!(world.declines()[0].1, 2, "the lease declined");
    Ok(())
}

/// launch-offers' "An old place that stays".
fn an_old_place_that_stays_is_declined(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let offer = Offer::new("launch-a", 1, half_an_hour(&world));
    let id = launched_from(&world, &offer)?;
    let holds = Holds {
        uncommitted: vec!["notes.md".into()],
        ..Holds::default()
    };
    world.place.set_holds(&id.0, holds);
    granted_again(&world, &offer);
    ensure_eq!(each_minute(&world, 10)?, 0, "the declines before");
    ensure_eq!(each_minute(&world, 3)?, 1, "the declines after");
    let declines = world.declines();
    ensure!(
        matches!(declines.as_slice(), [(_, 2, _, reason, words)]
            if reason == "blocked"
                && words.starts_with("an earlier place of its work still stands")
                && words.contains("notes.md")),
        "the declines: {declines:?}"
    );

    world.place.set_holds(&id.0, Holds::default());
    world.engine().settle(None);
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 1, format!("the places, left {left:?}"));
    ensure_eq!(world.declines().len(), 1, "the declines at the end");
    Ok(())
}

/// launch-offers' "The merge queue away for some minutes".
fn an_offer_waits_for_the_merge_queue(_: &()) -> Outcome {
    let away = "the merge queue is away";
    let world = World::new();
    world.keep_clone();
    let store = world.offers_drive();
    let looks = |what: &str| {
        for _ in 0..3 {
            let decided = world.decide_offers()?;
            store.settle();
            ensure!(
                decided.taken.is_empty()
                    && decided.declined.is_empty()
                    && decided.refused.is_empty()
                    && decided.launched.is_empty(),
                "{what}: {decided:?}"
            );
            ensure!(
                decided.left.iter().any(|left| left.2.contains(away)),
                "{what} says not why it waits: {decided:?}"
            );
            world.host.advance(60);
        }
        Ok::<(), String>(())
    };
    store.hold_settling();
    world.queue.unreadable(away);
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    looks("the offer")?;

    world.queue.readable();
    ensure_eq!(world.decide_offers()?.taken.len(), 1, "the takes");
    store.settle();
    world.queue.unreadable(away);
    looks("the take")?;
    let said = world.host.logged.calls();
    let said = said.iter().filter(|line| line.contains(away)).count();
    ensure_eq!(said, 2, "the lines of the log, one for each wait");

    world.queue.readable();
    let mut places = 0;
    for _ in 0..3 {
        places += world.decide_offers()?.launched.len();
        store.settle();
    }
    ensure_eq!(places, 1, "the places launched");
    Ok(())
}

/// launch-offers' "The fetcher away as a take is launched". A base that its
/// remote holds no more ends the take. A copy that names no default branch
/// asks for it before the base, whether the offer names its base or none.
fn a_take_waits_for_the_fetcher(_: &()) -> Outcome {
    let away = "the fetcher is away";
    let main = || Some("main".to_string());
    for (gone, unrecorded, base) in [
        (false, false, main()),
        (true, false, main()),
        (false, true, main()),
        (false, true, None),
    ] {
        let world = World::new();
        world.keep_clone();
        let store = world.offers_drive();
        world.bring_offer(&Offer {
            base,
            ..Offer::new("launch-a", 1, half_an_hour(&world))
        });
        ensure_eq!(world.decide_offers()?.taken.len(), 1, "the takes");
        store.settle();
        world.base_on_the_queues_remote("main")?;
        let remote = if unrecorded { ORIGIN } else { QUEUE_REMOTE };
        if unrecorded {
            world.git.default_unrecorded(REPOSITORY);
        }
        world.fetcher.refuse(REPOSITORY, remote, away);
        for _ in 0..3 {
            let decided = world.decide_offers()?;
            store.settle();
            ensure!(
                decided.refused.is_empty()
                    && decided.launched.is_empty()
                    && decided.left.iter().any(|left| left.2.contains(away)),
                "the take while the fetcher is away: {decided:?}"
            );
            world.host.advance(60);
        }
        let said = world.host.logged.calls();
        let said = said.iter().filter(|line| line.contains(away)).count();
        ensure_eq!(said, 1, "the lines of the log that say it waits");

        world.fetcher.answer(REPOSITORY, remote);
        if gone {
            world
                .git
                .drop_remote_branch(REPOSITORY, QUEUE_REMOTE, "main");
        }
        let (mut launched, mut refused) = (0, 0);
        for _ in 0..3 {
            let decided = world.decide_offers()?;
            launched += decided.launched.len();
            refused += decided.refused.len();
            store.settle();
        }
        ensure_eq!(
            (launched, refused),
            (usize::from(!gone), usize::from(gone)),
            format!("the places launched and the takes refused, the base gone: {gone}")
        );
    }
    Ok(())
}

/// launch-offers' "A kind gone between the take and the launch", and
/// drive-stores' "A refused take of an offer that names a stream, and of
/// one that names none".
fn a_launch_refused_after_its_take_ends_refused(_: &()) -> Outcome {
    a_refused_take_ends_refused(Some("work"))?;
    a_refused_take_ends_refused(None)
}

/// A take whose launch the drive refuses twice, and a take refused for good
/// whose end the drive refuses: each is left as it is, nobody is told that it
/// was refused, and the next look after the drive takes writes decides it.
fn a_take_that_the_drive_refuses_is_decided_later(_: &()) -> Outcome {
    for (gone, name) in [(false, "launched"), (true, "refused")] {
        let world = World::new();
        shared(&world, "work", None, &[]);
        world.keep_clone();
        holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
        host_locks(&world, vec![entry("acme", "review", 1, &hash_of('1'))]);
        let store = world.offers_drive();
        store.hold_settling();
        store.commit_as_another_host(&[Offer {
            kind: "acme/review@1".into(),
            ..Offer::new("launch-a", 1, half_an_hour(&world))
        }
        .event()]);
        world.decide_offers()?;
        if gone {
            world.host.remove_source("acme");
        }
        store.settle();
        store.refuse_every(Some("the disk is full"));
        for look in ["the first look", "the second look"] {
            let decided = world.decide_offers()?;
            ensure_eq!(
                (
                    decided.refused.len(),
                    decided.launched.len(),
                    decided.left.len()
                ),
                (0, 0, 1),
                format!("{name}, {look}: {decided:?}")
            );
        }
        let logged = world.host.logged.calls();
        let said = logged
            .iter()
            .filter(|line| line.contains("is left for a later look"));
        ensure_eq!(said.count(), 1, format!("{name}, the lines that name it"));
        store.refuse_every(None);
        let decided = world.decide_offers()?;
        ensure_eq!(
            (decided.launched.len(), decided.refused.len()),
            (usize::from(!gone), usize::from(gone)),
            format!("{name}, once the drive takes writes: {decided:?}")
        );
    }
    Ok(())
}

fn a_lease_that_runs_out_while_a_look_waits(_: &()) -> Outcome {
    let world = World::new();
    shared(&world, "work", None, &[]);
    world.keep_clone();
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    host_locks(&world, vec![entry("acme", "review", 1, &hash_of('1'))]);
    let store = world.offers_drive();
    store.hold_settling();
    store.commit_as_another_host(&[Offer {
        kind: "acme/review@1".into(),
        ..Offer::new("launch-a", 1, half_an_hour(&world))
    }
    .event()]);
    let taken = world.decide_offers()?;
    ensure_eq!(taken.taken.len(), 1, format!("the take: {taken:?}"));
    store.settle();
    let looks = world.engine();
    let other = world
        .host
        .settle_lock(&PlaceId::new("launch launch-a"), true);
    let look = std::thread::spawn(move || looks.decide_offers(OFFERED_DRIVE, HOST_ID));
    let began = std::time::Instant::now();
    while world.host.settles_waiting() == 0 && began.elapsed() < std::time::Duration::from_secs(20)
    {
        std::thread::yield_now();
    }
    ensure_eq!(world.host.settles_waiting(), 1, "the looks that wait");
    world.host.advance(31 * 60);
    drop(other);
    let decided = look.join().map_err(|_| "the look panicked")??;
    ensure_eq!(
        (decided.launched.len(), decided.refused.len()),
        (0, 0),
        format!("the look after the lease: {decided:?}")
    );
    Ok(())
}

/// An offer in `stream`, or in none, taken and refused once its kind's source
/// is gone: its place, which was never launched, ends refused, once, also where
/// the source is back before the lease runs out.
fn a_refused_take_ends_refused(stream: Option<&str>) -> Outcome {
    let world = World::new();
    shared(&world, "work", None, &[]);
    world.keep_clone();
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    host_locks(&world, vec![entry("acme", "review", 1, &hash_of('1'))]);
    let store = world.offers_drive();
    // The attachment stays named: the offer goes into the store itself.
    world.host.name_drive(OFFERED_DRIVE, "atlas");
    store.hold_settling();
    let offer = Offer {
        kind: "acme/review@1".into(),
        stream: stream.map(str::to_string),
        ..Offer::new("launch-a", 1, half_an_hour(&world))
    };
    store.commit_as_another_host(&[offer.event()]);
    let taken = world.decide_offers()?;
    ensure_eq!(taken.taken.len(), 1, format!("the decision: {taken:?}"));
    let place = taken.taken[0].2.clone();
    world.host.remove_source("acme");
    store.settle();
    // Another look at the same take comes as the first ends it, and waits.
    let other = world.engine();
    let host = world.host.clone();
    let (looks, looked) = std::sync::mpsc::channel();
    store.before_next_commit(move || {
        let second = std::thread::spawn(move || other.decide_offers(OFFERED_DRIVE, HOST_ID));
        let began = std::time::Instant::now();
        while host.settles_waiting() == 0
            && !second.is_finished()
            && began.elapsed() < std::time::Duration::from_secs(5)
        {
            std::thread::yield_now();
        }
        let _ = looks.send(second);
    });
    let decided = world.decide_offers()?;
    let second = looked.recv().map_err(|why| why.to_string())?;
    let second = second.join().map_err(|_| "the second look panicked")??;
    ensure!(second.refused.is_empty(), "refused twice: {second:?}");
    ensure_eq!(
        decided.refused.len(),
        1,
        format!("the decision: {decided:?}")
    );
    ensure!(
        !decided.refused[0].1.contains('\n'),
        "the refusal's words are not one line: {}",
        decided.refused[0].1
    );
    let named = named_lease("launch-a", 1);
    let events: Vec<Event> = store
        .events()
        .into_iter()
        .filter(|event| event.place() == Some(place.as_str()))
        .collect();
    let names: Vec<&str> = events.iter().map(Event::name).collect();
    ensure_eq!(names, vec!["v10.PlaceEnded"], "the place's events");
    for event in &events {
        ensure_eq!(lease_of(event), named, format!("{}'s lease", event.name()));
    }
    ensure_eq!(
        events[0].args()["outcome"],
        serde_json::json!("refused"),
        "the place's end"
    );
    ensure_eq!(
        store.taken().last().map(Vec::len),
        Some(1),
        "the events of the last commit"
    );
    ensure!(
        world.store.places().is_empty(),
        "a place stands on the host"
    );
    let records = world.drives.host().records();
    let own = records
        .iter()
        .filter(|event| event.place() == Some(place.as_str()));
    ensure_eq!(
        own.map(|event| event.name()).collect::<Vec<_>>(),
        vec!["v1.PlaceRegistered", "v1.PlaceUnregistered"],
        "what the host that refused it records of the place"
    );
    let again = world.decide_offers()?;
    ensure!(again.refused.is_empty(), "refused again: {again:?}");
    // With its source back the kind would launch, but the take has its end.
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    let stood = store.events();
    let third = world.decide_offers()?;
    ensure_eq!(
        (third.launched.len(), third.refused.len(), third.left.len()),
        (0, 0, 0),
        format!("the look once the source is back: {third:?}")
    );
    ensure!(store.events() == stood, "the third look wrote an event");
    ensure!(world.store.places().is_empty(), "a place was launched");
    Ok(())
}

/// The repository's kind `pair`, two stages, `first` then `second`, each
/// delivering commits, landing nothing.
fn pairs(world: &World) {
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "pair",
            false,
            vec![
                stage("first", Some(Deliverable::Commits), "{{brief}}"),
                stage("second", Some(Deliverable::Commits), "go on"),
            ],
        )],
    );
}

/// The place launched from the host's settled take of `offer`, its first
/// stage begun.
pub(crate) fn launched_from(world: &World, offer: &Offer) -> Result<PlaceId, String> {
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(offer);
    world.decide_offers()?;
    store.settle();
    let decided = world.decide_offers()?;
    ensure_eq!(
        decided.launched.len(),
        1,
        format!("the decision: {decided:?}")
    );
    let id = World::id(&offer.kind, &offer.name);
    world.settle(&id);
    Ok(id)
}

/// A kind whose first stage, `main.move`, runs
/// `rollway planning find {{params}}`, as Rollway's kind of a plan does.
fn finding() -> Kind {
    let rollway = CommandProgram::Named("rollway".into());
    let find = command_stage(rollway, &["planning", "find", "{{params}}"], None);
    update_of(UPDATE, find)
}

/// launch-offers' "An offer's parameters".
fn an_offers_parameters_reach_its_command(_: &()) -> Outcome {
    let text = "{\"item\": \"it's \\\"one\\\"\"}\r\n{{brief}} $HOME `date`\nnot JSON at all\n\n";
    let world = World::new();
    world.keep_clone();
    world.kinds.set_kinds(REPOSITORY, vec![finding()]);
    let offer = offer(&world, "launch-a", |offer| {
        offer.kind = "update".into();
        offer.parameters = Some(text.into());
    });
    let id = launched_from(&world, &offer)?;
    let words = the_move(&world, &offer.name, 1)?
        .session
        .ok_or("the first stage holds no session")?
        .command;
    let path = params_of(&world, &id);
    ensure_eq!(
        words,
        ["rollway", "planning", "find", path.as_str()].map(String::from),
        "the command's words"
    );
    ensure_eq!(
        world.store.file(&path).map(|(kept, _)| kept),
        Some(text.to_string()),
        "the file that the command is given"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    let events = world.offers_drive().events();
    let ours = events
        .iter()
        .filter(|event| event.name() != offer.event().name());
    let mut said: Vec<String> = ours.map(|event| event.args().to_string()).collect();
    said.push(serde_json::to_string(&held).unwrap_or_default());
    said.push(format!("{:?}", world.status(&id)?));
    said.extend(world.host.logged.calls());
    for part in ["it's", "`date`", "not JSON at all"] {
        ensure!(
            said.iter().all(|said| !said.contains(part)),
            "flume says the parameters' {part}"
        );
    }
    Ok(())
}

/// launch-offers' "An offer of version 7 with null parameters".
fn an_offer_of_version_7_with_null_parameters(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let none = |offer: &mut Offer| offer.parameters = Some(serde_json::Value::Null);
    let id = launched_from(&world, &offer(&world, "launch-a", none))?;
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(held.place.params, None, "the place's parameters");

    let world = World::new();
    world.keep_clone();
    world.kinds.set_kinds(REPOSITORY, vec![finding()]);
    world.bring_offer(&offer(&world, "launch-a", |offer| {
        none(offer);
        offer.kind = "update".into();
    }));
    let decided = world.decide_offers()?;
    ensure_eq!(
        decided.declined,
        vec![("launch-a".to_string(), 1, flume_core::Lack::Kind)],
        "the declines"
    );
    let words = world.declines().remove(0).4;
    ensure!(
        words.starts_with("the kind ")
            && words.contains(" is here, and the launch brought no parameters"),
        "the decline's words: {words}"
    );
    ensure_eq!(world.takes(), vec![], "the takes");
    Ok(())
}

/// launch-offers' "An offer that came before flume host started".
fn an_offer_from_before_the_start_is_taken_once(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.kinds.set_kinds(REPOSITORY, vec![finding()]);
    world.bring_offer(&offer(&world, "launch-a", |offer| {
        offer.kind = "update".into();
        offer.parameters = Some("{}".into());
    }));
    world.host.advance(10 * 60);
    for _ in 0..3 {
        world.restart();
        world.decide_offers()?;
    }
    ensure_eq!(world.takes().len(), 1, "the takes");
    ensure_eq!(launches(&world).len(), 1, "the launches");
    ensure_eq!(world.declines(), vec![], "the declines");
    Ok(())
}

/// Whether the stage `stage` of the place has started.
fn started(world: &World, id: &PlaceId, stage: &str) -> bool {
    world
        .stage_state(id, stage)
        .is_some_and(|state| state != StageState::NotReached)
}

/// launch-offers' "A renewal".
fn a_renewal_moves_the_leases_expiry(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    pairs(&world);
    let first = half_an_hour(&world);
    let offer = Offer {
        kind: "pair".into(),
        ..Offer::new("launch-a", 1, first)
    };
    let id = launched_from(&world, &offer)?;
    world.commit("pair/store-drives", &["first.rs"]);
    world.bring_offer(&Offer {
        expires_at: first + 30 * 60,
        ..offer.clone()
    });
    world.host.advance(31 * 60);
    world.settle(&id);
    ensure!(
        started(&world, &id, "second"),
        "the next stage did not start under the renewed lease: {:?}",
        world.stage_state(&id, "second")
    );
    let renewals = world
        .offers_drive()
        .taken()
        .into_iter()
        .flatten()
        .filter(|event| event.name() == LAUNCH_OFFERED)
        .count();
    ensure_eq!(renewals, 0, "the host's own offers");
    Ok(())
}

/// launch-offers' "A stage waiting past the expiry".
fn a_place_past_its_leases_expiry_starts_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    pairs(&world);
    let offer = Offer {
        kind: "pair".into(),
        ..Offer::new("launch-a", 1, half_an_hour(&world))
    };
    let id = launched_from(&world, &offer)?;
    world.commit("pair/store-drives", &["first.rs"]);
    world.host.advance(31 * 60);
    world.settle(&id);
    ensure!(
        !started(&world, &id, "second"),
        "the next stage started past the lease's expiry: {:?}",
        world.stage_state(&id, "second")
    );
    world.bring_offer(&Offer {
        expires_at: world.host.now() + 30 * 60,
        ..offer
    });
    world.settle(&id);
    ensure!(
        started(&world, &id, "second"),
        "the next stage did not start once the lease was renewed: {:?}",
        world.stage_state(&id, "second")
    );
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place's phase"
    );
    Ok(())
}

/// launch-offers' "A submission past the expiry".
fn a_place_past_its_leases_expiry_submits_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.queue.plan_submits(vec![Plan::Hold]);
    let offer = Offer::new("launch-a", 1, half_an_hour(&world));
    let id = launched_from(&world, &offer)?;
    deliver_fix(&world, &id);
    world.host.advance(31 * 60);
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(
        world.queue.log.count("submit"),
        0,
        "the submissions past the expiry"
    );
    world.bring_offer(&Offer {
        expires_at: world.host.now() + 30 * 60,
        ..offer
    });
    world.settle(&id);
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "the submissions once renewed"
    );
    Ok(())
}

/// merge-queue-profile's "Whose the submissions of three places are".
fn a_submit_names_its_place_and_its_launch(_: &()) -> Outcome {
    let by = |launch: Option<&str>| LaunchedBy::Caller {
        launch: launch.map(String::from),
    };
    let lease = LaunchedBy::Lease {
        launch: "launch-a".into(),
        number: 3,
    };
    for launch_by in [lease, by(Some("unit-7f3a")), by(None)] {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = match &launch_by {
            LaunchedBy::Lease { launch, number } => {
                world.keep_clone();
                launched_from(&world, &Offer::new(launch, *number, half_an_hour(&world)))?
            }
            LaunchedBy::Caller { launch: given } => {
                let asked = Launch {
                    id: given.clone(),
                    ..launch("fix", "one", Some("x"))
                };
                let id = launched(&world.engine.launch(&asked))?.place;
                world.settle(&id);
                id
            }
        };
        deliver_fix(&world, &id);
        world.settle(&id);
        let place = world.status(&id)?.store_id;
        let subject = match &launch_by {
            LaunchedBy::Lease { .. } => "chore: store drives",
            LaunchedBy::Caller { .. } => "chore: one",
        };
        let of = SubmissionOf {
            place: place.ok_or("status names the place's id in the store not")?,
            launch: launch_by,
            number: 1,
            subject: Some(subject.into()),
        };
        ensure_eq!(world.queue.asked_as(), vec![of], "whose the submits were");
    }
    Ok(())
}

/// launch-offers' "An old place that holds files".
fn a_newer_lease_waits_for_an_old_place_with_files(_: &()) -> Outcome {
    for ended in [false, true] {
        let world = World::new();
        world.keep_clone();
        let offer = Offer::new("launch-a", 1, half_an_hour(&world));
        let id = launched_from(&world, &offer)?;
        let holds = Holds {
            uncommitted: vec!["notes.md".into()],
            ..Holds::default()
        };
        world.place.set_holds(&id.0, holds);
        if ended {
            let dropped = world.engine().drop_place(&id, true);
            ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        }
        world.bring_offer(&Offer {
            lease: 2,
            expires_at: half_an_hour(&world),
            ..offer
        });
        for _ in 0..2 {
            let decided = world.decide_offers()?;
            world.offers_drive().settle();
            ensure!(decided.taken.is_empty(), "taken beside it: {decided:?}");
            let why = &decided.left.first().ok_or("nothing was left")?.2;
            ensure!(why.contains(&id.0) && why.contains("notes.md"), "{why}");
        }
        let failures = world.status(&id)?.failures;
        ensure!(
            failures
                .iter()
                .any(|of| of.contains("lease 2") && of.contains("notes.md")),
            "status says not what waits: {failures:?}"
        );
        ensure!(world.place.exists(&id.0), "the files went");

        world.place.set_holds(&id.0, Holds::default());
        world.engine().settle(None);
        let mut launched = 0;
        for _ in 0..4 {
            launched += world.decide_offers()?.launched.len();
            world.offers_drive().settle();
        }
        ensure_eq!(launched, 1, "the places launched at lease 2");
    }
    Ok(())
}

/// The offers decided and settled in turn, as flume host's lead does: how
/// many places were launched, with what the last look left.
fn looks(world: &World) -> Result<(usize, Vec<String>), String> {
    let mut launched = 0;
    let mut left = vec![];
    for _ in 0..5 {
        let decided = world.decide_offers()?;
        ensure!(decided.refused.is_empty(), "a refused launch: {decided:?}");
        world.offers_drive().settle();
        launched += decided.launched.len();
        left = decided.left.into_iter().map(|(_, _, why)| why).collect();
    }
    Ok((launched, left))
}

/// `offer` granted again at lease 2, for half an hour from now.
fn granted_again(world: &World, offer: &Offer) -> Offer {
    let again = Offer {
        lease: 2,
        expires_at: half_an_hour(world),
        ..offer.clone()
    };
    world.bring_offer(&again);
    again
}

/// The offer of the base place `train--spring` at lease 1, in a repository
/// that declares its kind.
fn offered_spring(world: &World) -> Offer {
    world.keep_clone();
    world.terminal.add_session("ops", AgentState::Waiting);
    let kinds = vec![train_naming("mend", None), mend()];
    world.kinds.set_kinds(REPOSITORY, kinds);
    Offer {
        kind: "train".into(),
        name: "spring".into(),
        ..Offer::new("launch-bolt", 1, half_an_hour(world))
    }
}

/// launch-offers' "An old place that had commits".
fn a_newer_lease_goes_on_from_a_kept_branch(_: &()) -> Outcome {
    for (kind, name) in [("fix", "store-drives"), ("train", "spring")] {
        let world = World::new();
        let spring = offered_spring(&world);
        let offer = Offer {
            kind: kind.into(),
            name: name.into(),
            ..spring
        };
        let id = launched_from(&world, &offer)?;
        let branch = format!("{kind}/{name}");
        let head = world.commit(&branch, &["mend.rs"]);
        granted_again(&world, &offer);
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 1, format!("the places of {kind}, left {left:?}"));
        let held = world.held(&id).ok_or("no place at lease 2")?;
        ensure_eq!(held.phase, Phase::Live, "{kind}'s phase");
        ensure_eq!(held.place.take_up, Some(head.clone()), "{kind}'s take-up");
        let now = world.git.branch_head(REPOSITORY, &branch);
        ensure_eq!(now, Some(head.clone()), "{kind}'s branch");
        // A launch that a stop cut off is finished, and its branch stays.
        if kind == "train" {
            let by = world.host.another_command();
            world.making(&id, by.clone());
            world.host.end_command(&by);
            world.engine().settle(None);
            let held = world.held(&id).ok_or("the cut off launch was undone")?;
            ensure_eq!(held.phase, Phase::Live, "the phase once finished");
            let now = world.git.branch_head(REPOSITORY, &branch);
            ensure_eq!(now, Some(head), "the branch once finished");
        }
        ensure_eq!(world.queue.log.count("close"), 0, "the closes");
        ensure_eq!(world.place.log.count("remove_branch"), 0, "the removals");
        let opens = usize::from(kind == "train");
        ensure_eq!(world.queue.log.count("open"), opens, "the opens");
    }
    Ok(())
}

/// launch-offers' "A newer try goes on from the drafts".
fn a_newer_try_keeps_the_drafts(_: &()) -> Outcome {
    for launch in ["launch-a", "launch-b"] {
        let world = World::new();
        world.keep_clone();
        world.bind_claims();
        world.kinds.set_kinds(REPOSITORY, vec![paper(false)]);
        let offer = Offer {
            kind: "paper".into(),
            name: "cache".into(),
            ..try_of(&world, "launch-a", "work-1")
        };
        let id = launched_from(&world, &offer)?;
        let round = FakeClaimStore::waiting(&["a@1"]);
        world.answers(&id, round.clone());
        let origin = world.origin(&id);
        match launch == offer.launch {
            true => {
                granted_again(&world, &offer);
            }
            false => {
                world.host.advance(60);
                world.bring_offer(&Offer {
                    launch: launch.into(),
                    expires_at: half_an_hour(&world),
                    ..offer
                });
            }
        }
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 1, format!("{launch}: the places, left {left:?}"));
        let held = world.held(&id).ok_or("no place of the newer try")?;
        ensure_eq!(held.phase, Phase::Live, "{launch}: its phase");
        ensure_eq!(
            world.claim_store.log.count("withdraw"),
            0,
            "{launch}: the withdrawals"
        );
        ensure_eq!(
            world.claim_store.round(&origin, None, &held.place.drive),
            round,
            "{launch}: what waits"
        );
    }
    Ok(())
}

/// launch-offers' "A base place's branch that is gone from its remote".
fn a_newer_lease_opens_a_branch_that_is_gone(_: &()) -> Outcome {
    let world = World::new();
    let offer = offered_spring(&world);
    let id = launched_from(&world, &offer)?;
    let head = world.git.branch_head(REPOSITORY, "train/spring");
    let head = head.ok_or("no branch of the base place")?;
    world.git.delete_branch(REPOSITORY, "train/spring");
    world.queue.copy_lags(REPOSITORY, "train/spring", &head);
    let words = "no route to the remote";
    world.fetcher.refuse(REPOSITORY, QUEUE_REMOTE, words);
    granted_again(&world, &offer);
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 0, "the launches while the branch is unread");
    ensure!(left.iter().any(|why| why.contains(words)), "{left:?}");
    ensure_eq!(world.queue.log.count("open"), 1, "the opens while unread");

    world.fetcher.answer(REPOSITORY, QUEUE_REMOTE);
    let (launched, left) = looks(&world)?;
    ensure_eq!(
        launched,
        1,
        format!("the launches once it is gone: {left:?}")
    );
    ensure_eq!(world.queue.log.count("open"), 2, "the opens");
    let held = world.held(&id).ok_or("no place at lease 2")?;
    ensure_eq!(held.place.take_up, None, "what it took up");
    Ok(())
}

/// The base place `train--spring` with one unit landed on its branch and one
/// half built, whose computer sleeps past both leases: the offers of the base
/// place and of the half built unit, and that unit's place and its commit.
struct Asleep {
    spring: Offer,
    landed: Offer,
    half: Offer,
    half_id: PlaceId,
    commit: Revision,
}

fn asleep(world: &World, remote: bool) -> Result<Asleep, String> {
    let on_the_remote = |branch: &str| match remote {
        true => world.base_on_the_queues_remote(branch),
        false => Ok(()),
    };
    let spring = offered_spring(world);
    on_the_remote("main")?;
    launched_from(world, &spring)?;
    on_the_remote("train/spring")?;
    let unit = |launch: &str, name: &str| Offer {
        name: name.into(),
        base: Some("train/spring".into()),
        ..Offer::new(launch, 1, half_an_hour(world))
    };
    let landed = unit("launch-landed", "one");
    let one = launched_from(world, &landed)?;
    let cut = world.git.branch_head(REPOSITORY, "train/spring");
    deliver_fix(world, &one);
    for _ in 0..4 {
        world.engine().settle(None);
    }
    ensure!(
        world.git.branch_head(REPOSITORY, "train/spring") != cut,
        "the first unit did not land"
    );
    on_the_remote("train/spring")?;
    world.offers_drive().settle();
    let half = unit("launch-half", "two");
    let half_id = launched_from(world, &half)?;
    let commit = world.commit("fix/two", &["half.rs"]);
    world.host.advance(3 * 60 * 60);
    Ok(Asleep {
        spring,
        landed,
        half,
        half_id,
        commit,
    })
}

/// launch-offers' "A computer that slept over a base place" and "A file that
/// nobody committed".
fn a_base_place_goes_on_when_its_computer_is_back(_: &()) -> Outcome {
    for (remote, file) in [(true, false), (false, false), (true, true), (false, true)] {
        let case = format!("remote {remote}, file {file}");
        let world = World::new();
        let of = asleep(&world, remote)?;
        if file {
            let holds = Holds {
                uncommitted: vec!["notes.md".into()],
                ..Holds::default()
            };
            world.place.set_holds(&of.half_id.0, holds);
        }
        let head = world.git.branch_head(REPOSITORY, "train/spring");
        let old = world.held(&of.half_id).and_then(|held| held.trace);

        // The unit's place stands on the branch, and holds up nothing.
        granted_again(&world, &of.spring);
        let (launched, left) = looks(&world)?;
        ensure_eq!(
            launched,
            1,
            format!("{case}: the base place, left {left:?}")
        );
        let spring = world.held(&World::id("train", "spring"));
        let spring = spring.ok_or("no base place at lease 2")?;
        ensure_eq!(spring.phase, Phase::Live, "{case}: its phase");
        ensure_eq!(spring.place.take_up, head, "{case}: what it took up");
        let half = world.held(&of.half_id).ok_or("the unit's place went")?;
        ensure_eq!(half.phase, Phase::Live, "{case}: the unit's phase");
        ensure_eq!(half.trace, old, "{case}: the unit's place");

        // Its own lease decides about it, and the landed unit is left alone.
        granted_again(&world, &of.half);
        granted_again(&world, &of.landed);
        if file {
            let (launched, left) = looks(&world)?;
            ensure_eq!(launched, 0, "{case}: launched beside the file");
            ensure!(
                left.iter()
                    .any(|why| why.contains(&of.half_id.0) && why.contains("notes.md")),
                "{case}: {left:?}"
            );
            ensure!(world.place.exists(&of.half_id.0), "{case}: the file went");
            world.place.set_holds(&of.half_id.0, Holds::default());
            world.engine().settle(None);
        }
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 1, format!("{case}: the units, left {left:?}"));
        let half = world.held(&of.half_id).ok_or("no unit at lease 2")?;
        ensure!(half.trace != old, "{case}: the unit's place is the old one");
        let taken = half.place.take_up;
        ensure_eq!(taken, Some(of.commit.clone()), "{case}: the unit's take-up");
        let now = world.git.branch_head(REPOSITORY, "fix/two");
        ensure_eq!(now, Some(of.commit), "{case}: the unit's branch");
        ensure!(
            world.held(&World::id("fix", "one")).is_none(),
            "{case}: the landed unit is built again"
        );
        let now = world.git.branch_head(REPOSITORY, "train/spring");
        ensure_eq!(now, head, "{case}: the base place's branch");
        ensure_eq!(world.queue.log.count("open"), 1, "{case}: the opens");
        ensure_eq!(world.queue.log.count("close"), 0, "{case}: the closes");
    }
    Ok(())
}

/// launch-offers' "Another computer takes the newer lease".
fn another_computer_takes_a_base_place_up(_: &()) -> Outcome {
    let first = "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0";
    for remote in [true, false] {
        let world = World::new();
        let offer = offered_spring(&world);
        world.queue.copy_lacks(REPOSITORY, "train/spring");
        // What landed is on the remote, and this computer never held it.
        let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
        world.git.set_branch(REPOSITORY, "elsewhere", &main);
        let head = world.commit("elsewhere", &["one.rs"]);
        world.git.delete_branch(REPOSITORY, "elsewhere");
        if remote {
            world.base_on_the_queues_remote("main")?;
            world
                .git
                .push_remote(REPOSITORY, QUEUE_REMOTE, "train/spring", &head);
        }
        world.bring_offer(&offer);
        world.bring_take("launch-bolt", 1, first, "hst-other");
        world.host.advance(60 * 60);
        granted_again(&world, &offer);
        let (launched, left) = looks(&world)?;
        ensure_eq!(world.queue.log.count("open"), 0, "the opens");
        ensure_eq!(launched, usize::from(remote), format!("left {left:?}"));
        if remote {
            let held = world.held(&World::id("train", "spring"));
            let held = held.ok_or("no place at lease 2")?;
            ensure_eq!(held.phase, Phase::Live, "its phase");
            ensure_eq!(held.place.take_up, Some(head), "what it took up");
        } else {
            let declines = world.declines();
            ensure!(
                matches!(declines.as_slice(), [(_, 2, _, lack, words)]
                    if lack == "blocked" && words.contains("train/spring")),
                "the declines: {declines:?}"
            );
        }
    }

    // The first computer comes back once another holds lease 2.
    let world = World::new();
    let of = asleep(&world, true)?;
    let head = world.git.branch_head(REPOSITORY, "train/spring");
    granted_again(&world, &of.spring);
    world.bring_take("launch-bolt", 2, first, "hst-other");
    let (launched, _) = looks(&world)?;
    ensure_eq!(launched, 0, "launched beside the other computer's");
    ensure!(
        world.held(&World::id("train", "spring")).is_none(),
        "the old place stands"
    );
    ensure_eq!(world.queue.log.count("close"), 0, "the closes");
    let now = world.git.branch_head(REPOSITORY, "train/spring");
    ensure_eq!(now, head, "the branch");
    let half = world.held(&of.half_id).ok_or("the unit's place went")?;
    ensure_eq!(half.phase, Phase::Live, "the unit's phase");
    Ok(())
}

/// The offer in version 9 of the planned work `work`, as `launch`.
fn try_of(world: &World, launch: &str, work: &str) -> Offer {
    Offer {
        work: Some(work.into()),
        ..Offer::new(launch, 1, half_an_hour(world))
    }
}

/// The first try of `offer`'s work, launched, with one commit on its branch
/// and nothing merged, and ended where `ended`: its place and that commit.
fn first_try(world: &World, offer: &Offer, ended: bool) -> Result<(PlaceId, Revision), String> {
    let id = launched_from(world, offer)?;
    let head = world.commit(&format!("{}/{}", offer.kind, offer.name), &["mend.rs"]);
    if ended {
        let dropped = world.engine().drop_place(&id, true);
        ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        world.offers_drive().settle();
    }
    Ok((id, head))
}

/// launch-offers' "A second try of a unit".
fn a_second_try_goes_on_from_the_kept_branch(_: &()) -> Outcome {
    for (kind, name, ended) in [
        ("fix", "store-drives", true),
        ("fix", "store-drives", false),
        ("train", "spring", false),
    ] {
        let case = format!("{kind}, ended {ended}");
        let world = World::new();
        let spring = offered_spring(&world);
        let offer = Offer {
            kind: kind.into(),
            name: name.into(),
            ..spring
        };
        let of = |launch: &str| Offer {
            launch: launch.into(),
            work: Some("work-1".into()),
            expires_at: half_an_hour(&world),
            ..offer.clone()
        };
        let (id, head) = first_try(&world, &of("launch-a"), ended)?;
        world.host.advance(60 * 60);
        world.bring_offer(&of("launch-b"));
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 1, format!("{case}: the places, left {left:?}"));
        let held = world.held(&id).ok_or("no place of the second try")?;
        ensure_eq!(held.phase, Phase::Live, "{case}: its phase");
        let launch = held.place.launch_id.as_deref();
        ensure_eq!(launch, Some("launch-b"), "{case}: its launch");
        ensure_eq!(held.place.take_up, Some(head.clone()), "{case}: its start");
        let branch = format!("{kind}/{name}");
        let now = world.git.branch_head(REPOSITORY, &branch);
        ensure_eq!(now, Some(head), "{case}: its branch");
        ensure_eq!(world.declines(), vec![], "{case}: the declines");
        ensure_eq!(record(&world, &branch), None, "{case}: the record");
        ensure_eq!(world.place.log.count("set_aside"), 0, "{case}: moves aside");
        ensure_eq!(world.queue.log.count("close"), 0, "{case}: the closes");
    }
    Ok(())
}

/// launch-offers' "A second try with no kept branch".
fn a_second_try_with_no_kept_branch(_: &()) -> Outcome {
    let first = "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0";
    let world = World::new();
    world.keep_clone();
    world.bring_offer(&try_of(&world, "launch-a", "work-1"));
    world.bring_take("launch-a", 1, first, "hst-other");
    world.host.advance(60 * 60);
    world.bring_offer(&try_of(&world, "launch-b", "work-1"));
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 1, format!("the places, left {left:?}"));
    let held = world.held(&World::id("fix", "store-drives"));
    let held = held.ok_or("no place of the second try")?;
    ensure_eq!(held.place.take_up, None, "what it took up");
    let main = world.git.branch_head(REPOSITORY, "main");
    ensure_eq!(Some(held.place.base_revision), main, "where it starts");
    Ok(())
}

/// launch-offers' "A second try beside files that nobody committed".
fn a_second_try_waits_for_files(_: &()) -> Outcome {
    for ended in [true, false] {
        let world = World::new();
        world.keep_clone();
        let offer = try_of(&world, "launch-a", "work-1");
        let id = launched_from(&world, &offer)?;
        let head = world.commit("fix/store-drives", &["mend.rs"]);
        let holds = Holds {
            uncommitted: vec!["notes.md".into()],
            ..Holds::default()
        };
        world.place.set_holds(&id.0, holds);
        if ended {
            let dropped = world.engine().drop_place(&id, true);
            ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
            world.offers_drive().settle();
        }
        world.bring_offer(&try_of(&world, "launch-b", "work-1"));
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 0, "launched beside the file");
        ensure!(
            left.iter()
                .any(|why| why.contains(&id.0) && why.contains("notes.md")),
            "{left:?}"
        );
        ensure!(world.place.exists(&id.0), "the file went");

        world.place.set_holds(&id.0, Holds::default());
        world.engine().settle(None);
        let (launched, left) = looks(&world)?;
        ensure_eq!(launched, 1, format!("the places, left {left:?}"));
        let held = world.held(&id).ok_or("no place of the second try")?;
        ensure_eq!(held.place.take_up, Some(head), "what it took up");
    }
    Ok(())
}

/// launch-offers' "A branch of other work under the same name".
fn a_branch_of_other_work_moves_aside(_: &()) -> Outcome {
    let branch = "fix/store-drives";
    let moved = "fix/store-drives--launch-a-1";
    for recorded in [true, false] {
        let world = World::new();
        world.keep_clone();
        let (id, head) = first_try(&world, &try_of(&world, "launch-a", "work-1"), true)?;
        let before = record(&world, branch).ok_or("no record of the kept branch")?;
        if !recorded {
            let key = HostKey::Kept {
                repository: REPOSITORY.into(),
                branch: branch.into(),
            };
            let version = world.store.read_host(&key).ok_or("no record")?.version;
            world.store.write_host(&key, Some(version), None);
        }
        world.bring_offer(&try_of(&world, "launch-b", "work-2"));
        let (launched, left) = looks(&world)?;
        if !recorded {
            ensure_eq!(launched, 0, "launched over a branch that is not flume's");
            let now = world.git.branch_head(REPOSITORY, branch);
            ensure_eq!(now, Some(head), "the branch that is not flume's");
            let declines = world.declines();
            ensure!(
                matches!(declines.as_slice(), [(_, 1, _, lack, words)]
                    if lack == "blocked" && words.contains(branch)),
                "the declines: {declines:?}"
            );
            continue;
        }
        ensure_eq!(launched, 1, format!("the places, left {left:?}"));
        let held = world.held(&id).ok_or("no place of the other work")?;
        ensure_eq!(held.place.take_up, None, "what it took up");
        let main = world.git.branch_head(REPOSITORY, "main");
        let now = world.git.branch_head(REPOSITORY, branch);
        ensure_eq!(now, main, "the new branch");
        let now = world.git.branch_head(REPOSITORY, moved);
        ensure_eq!(now, Some(head.clone()), "the branch moved aside");
        ensure_eq!(record(&world, moved), Some(before), "its record");
        ensure_eq!(record(&world, branch), None, "the record of the old name");
        let said = world.host.logged.calls();
        ensure!(
            said.iter()
                .any(|line| line.contains(moved) && line.contains(&head.0)),
            "the log names not the branch moved aside: {said:?}"
        );
    }
    Ok(())
}

/// launch-offers' "An offer that names no planned work".
fn an_offer_of_no_planned_work_moves_nothing(_: &()) -> Outcome {
    for parameters in [None, Some(serde_json::Value::Null)] {
        let world = World::new();
        world.keep_clone();
        let (_, head) = first_try(&world, &try_of(&world, "launch-a", "work-1"), true)?;
        world.bring_offer(&Offer {
            parameters,
            ..Offer::new("launch-b", 1, half_an_hour(&world))
        });
        let (launched, _) = looks(&world)?;
        ensure_eq!(launched, 0, "the places");
        let declines = world.declines();
        ensure!(
            matches!(declines.as_slice(), [(_, 1, _, lack, words)]
                if lack == "blocked" && words.contains(&head.0)),
            "the declines: {declines:?}"
        );
        let now = world.git.branch_head(REPOSITORY, "fix/store-drives");
        ensure_eq!(now, Some(head), "the kept branch");
    }
    Ok(())
}

/// The fix `store-drives` launched by hand, with a commit of its own, and
/// dropped, its branch kept: from the branch's head `from` where it is given.
/// The branch's head.
fn kept_by_hand(world: &World, from: Option<&Revision>) -> Result<Revision, String> {
    let asked = Launch {
        take_up: from.cloned(),
        ..launch("fix", "store-drives", Some("x"))
    };
    let id = launched(&world.engine().launch(&asked))?.place;
    world.settle(&id);
    let head = world.commit("fix/store-drives", &["by-hand.rs"]);
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    Ok(head)
}

/// The fix `store-drives` of the planned work `work-1` of another drive, with
/// one commit, and dropped, its branch kept. The branch's head.
fn kept_for_another_drive(world: &World) -> Result<Revision, String> {
    let other = "drv-other";
    let store = world.drives.open(other);
    world.host.set_attached_drives(&[other]);
    store.commit_as_another_host(&[try_of(world, "launch-a", "work-1").event()]);
    let mut places = 0;
    for _ in 0..3 {
        places += world.engine().decide_offers(other, HOST_ID)?.launched.len();
        store.settle();
    }
    ensure_eq!(places, 1, "the places of the other drive");
    let id = World::id("fix", "store-drives");
    world.settle(&id);
    let head = world.commit("fix/store-drives", &["mend.rs"]);
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    store.settle();
    Ok(head)
}

/// launch-offers' "A branch of no planned work of the drive".
fn a_branch_of_no_work_of_the_drive_is_never_moved(_: &()) -> Outcome {
    let branch = "fix/store-drives";
    for left_by in ["hand", "an offer of no work", "another drive"] {
        let world = World::new();
        world.keep_clone();
        let head = match left_by {
            "hand" => kept_by_hand(&world, None)?,
            "another drive" => kept_for_another_drive(&world)?,
            _ => {
                let offer = Offer::new("launch-a", 1, half_an_hour(&world));
                first_try(&world, &offer, true)?.1
            }
        };
        let before = record(&world, branch).ok_or("no record of the kept branch")?;
        world.bring_offer(&try_of(&world, "launch-b", "work-2"));
        let (launched, _) = looks(&world)?;
        ensure_eq!(launched, 0, "{left_by}: the places");
        let declines = world.declines();
        ensure!(
            matches!(declines.as_slice(), [(launch, 1, _, lack, words)]
                if launch == "launch-b" && lack == "blocked"
                    && words.contains(branch) && words.contains(&head.0)),
            "{left_by}: the declines: {declines:?}"
        );
        ensure_eq!(world.place.log.count("set_aside"), 0, "{left_by}: moves");
        let now = world.git.branch_head(REPOSITORY, branch);
        ensure_eq!(now, Some(head), "{left_by}: the branch");
        ensure_eq!(record(&world, branch), Some(before), "{left_by}: record");
    }
    Ok(())
}

/// launch-offers' "A second try whose branch is refused".
fn a_second_try_whose_branch_is_refused_ends_refused(_: &()) -> Outcome {
    let branch = "fix/store-drives";
    let world = World::new();
    world.keep_clone();
    let (_, first) = first_try(&world, &try_of(&world, "launch-a", "work-1"), true)?;
    // A person took the work up by hand, so the branch is theirs.
    world.host.advance(60);
    let head = kept_by_hand(&world, Some(&first))?;
    world.bring_offer(&try_of(&world, "launch-b", "work-1"));
    let (mut launched, mut refused) = (0, vec![]);
    for _ in 0..5 {
        let decided = world.decide_offers()?;
        world.offers_drive().settle();
        launched += decided.launched.len();
        refused.extend(decided.refused);
    }
    ensure_eq!(launched, 0, "the places");
    let [(place, words)] = refused.as_slice() else {
        return Err(format!("not refused once: {refused:?}"));
    };
    ensure!(
        words.contains(branch) && words.contains(&head.0),
        "the words name not the branch: {words}"
    );
    ensure_eq!(world.declines(), vec![], "the declines");
    let events = world.offers_drive().events();
    let ends: Vec<_> = events
        .iter()
        .filter(|event| event.name() == PLACE_ENDED && event.place() == Some(place.as_str()))
        .collect();
    ensure_eq!(ends.len(), 1, "the ends of the second try");
    ensure_eq!(
        ends[0].args()["outcome"],
        serde_json::json!("refused"),
        "the end"
    );
    let said = ends[0].args()["reason"]["text"].to_string();
    ensure!(
        said.contains(branch),
        "the end names not the branch: {said}"
    );
    ensure_eq!(lease_of(ends[0]), named_lease("launch-b", 1), "its lease");
    ensure_eq!(world.place.log.count("set_aside"), 0, "the moves aside");
    let now = world.git.branch_head(REPOSITORY, branch);
    ensure_eq!(now, Some(head), "the branch");
    Ok(())
}

/// launch-offers' "A second try beside a submission".
fn a_second_try_beside_a_submission(_: &()) -> Outcome {
    let branch = "fix/store-drives";
    for lands in [false, true] {
        let world = World::new();
        world.keep_clone();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = launched_from(&world, &try_of(&world, "launch-a", "work-1"))?;
        deliver_fix(&world, &id);
        world.settle(&id);
        let held = world.held(&id).ok_or("the first place is gone")?;
        let entry = held.submission.id.clone().ok_or("no submission")?;
        let head = world.git.branch_head(REPOSITORY, branch);
        if lands {
            world.queue.decide_entry(REPOSITORY, &entry, Plan::Land);
        }
        world.bring_offer(&try_of(&world, "launch-b", "work-1"));
        let (launched, left) = looks(&world)?;
        ensure_eq!(
            launched,
            usize::from(!lands),
            format!("lands {lands}: the places, left {left:?}")
        );
        let first = world.queue.submissions(REPOSITORY, branch).into_iter();
        let first = first
            .map(|of| (of.id, of.state))
            .find(|(of, _)| *of == entry);
        let (_, state) = first.ok_or("the merge queue holds no submission")?;
        let takes = world.takes();
        let second = takes.iter().filter(|(launch, ..)| launch == "launch-b");
        ensure_eq!(second.count(), usize::from(!lands), "lands {lands}: takes");
        if lands {
            ensure!(
                matches!(state, SubmissionState::Landed { .. }),
                "the submission: {state:?}"
            );
            let events = world.offers_drive().events();
            let ends = events.iter().filter(|event| event.name() == PLACE_ENDED);
            let ends: Vec<_> = ends.map(|end| end.args()["outcome"].clone()).collect();
            ensure_eq!(ends, vec![serde_json::json!("landed")], "the ends");
            continue;
        }
        ensure_eq!(state, SubmissionState::Withdrawn, "the submission");
        let held = world.held(&id).ok_or("no place of the second try")?;
        ensure_eq!(held.place.take_up, head, "what it took up");
    }
    Ok(())
}

/// launch-offers' "An offer that is withdrawn or tried again".
fn an_offer_withdrawn_or_tried_again_starts_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.bring_offer(&try_of(&world, "launch-a", "work-1"));
    world.host.advance(31 * 60);
    let (launched, _) = looks(&world)?;
    ensure_eq!(launched, 0, "launched past its expiry");
    ensure_eq!(world.takes().len(), 0, "the takes past its expiry");

    world.bring_offer(&Offer {
        expires_at: half_an_hour(&world),
        ..try_of(&world, "launch-a", "work-1")
    });
    world.bring_offer(&try_of(&world, "launch-b", "work-1"));
    let (launched, left) = looks(&world)?;
    ensure_eq!(launched, 1, format!("the places, left {left:?}"));
    let takes = world.takes();
    ensure!(
        matches!(takes.as_slice(), [(launch, ..)] if launch == "launch-b"),
        "the takes: {takes:?}"
    );
    Ok(())
}

/// launch-offers' "An offer that names a saved commit".
fn an_offer_of_a_saved_commit_is_declined(_: &()) -> Outcome {
    let saved = "5598233e9f0c2b3a5598233e9f0c2b3a5598233e";
    let world = World::new();
    world.keep_clone();
    let (_, head) = first_try(&world, &try_of(&world, "launch-a", "work-1"), true)?;
    world.bring_offer(&Offer {
        saved: Some(saved.into()),
        ..try_of(&world, "launch-b", "work-1")
    });
    let (launched, _) = looks(&world)?;
    ensure_eq!(launched, 0, "the places");
    let declines = world.declines();
    ensure!(
        matches!(declines.as_slice(), [(launch, 1, _, lack, words)]
            if launch == "launch-b" && lack == "blocked" && words.contains(saved)),
        "the declines: {declines:?}"
    );
    let now = world.git.branch_head(REPOSITORY, "fix/store-drives");
    ensure_eq!(now, Some(head), "the kept branch");
    Ok(())
}

/// launch-offers' "An offer at the next number".
fn a_replaced_lease_drops_its_place(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let offer = Offer::new("launch-a", 1, half_an_hour(&world));
    let id = launched_from(&world, &offer)?;
    let place = world
        .status(&id)?
        .store_id
        .ok_or("status names the place's id in the store not")?;
    let closes = world.terminal.log.count("close");
    world.bring_offer(&Offer {
        lease: 2,
        expires_at: world.host.now() + 30 * 60,
        ..offer
    });
    let decided = world.decide_offers()?;
    ensure_eq!(decided.dropped, vec![place.clone()], "the places dropped");
    let events = world.offers_drive().events();
    let ended = events
        .iter()
        .position(|event| event.name() == PLACE_ENDED && event.place() == Some(place.as_str()))
        .ok_or("the store holds no end of the place")?;
    ensure_eq!(
        events[ended].args()["outcome"],
        serde_json::json!("dropped"),
        "the place's end"
    );
    ensure_eq!(
        lease_of(&events[ended]),
        named_lease("launch-a", 1),
        "the end's lease"
    );
    let taken = events.iter().position(|event| match event {
        Event::LeaseTaken(take) => take.lease == 2,
        _ => false,
    });
    ensure!(
        taken.is_none_or(|taken| ended < taken),
        "a take of lease 2 came before the place's end"
    );
    ensure!(
        world.terminal.log.count("close") > closes,
        "the place's agent was not ended"
    );
    ensure!(
        world.place.log.count("remove") > 0,
        "the place was not removed"
    );
    Ok(())
}
