//! Every scenario of the suite, for the coverage check, and the
//! scenarios that hold the suite itself to the statement.

use crate::fake_harness::*;
use crate::scenario::{failures, Cited};
use crate::seams::place::{self, PlaceHarness};
use crate::seams::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::collections::BTreeMap;

/// Every scenario of the suite: each seam's, the engine's and the
/// suite's own, by name with its citations.
pub fn every() -> Vec<Cited> {
    let mut every: Vec<Cited> = vec![];
    every.extend(
        place::scenarios::<FakePlaceHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        kinds::scenarios::<FakeKindsHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        change::scenarios::<FakeChangeHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        agent::scenarios::<FakeAgentHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        terminal::scenarios::<FakeTerminalHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        window::scenarios::<FakeWindowHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        merge_queue::scenarios::<FakeMergeQueueHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        merge_queue::base_place_scenarios::<FakeMergeQueueHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        merge_queue::claim_scenarios::<FakeMergeQueueHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        store::scenarios::<FakeStoreHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        drive::scenarios::<FakeDriveStoreHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        history::scenarios::<FakeHistoryHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        claim_store::scenarios::<FakeClaimStoreHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::seams::inbox::scenarios::<FakeInboxHarness>()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(crate::engine::scenarios().iter().map(Scenario::cited));
    every.extend(
        crate::engine::drive_store::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::submitters::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::proposing_stages::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::message_delivery::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::agent_processes::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::sent_notes::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::live_controls::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::merge_requests::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::launch_offers::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::launch_ids::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::launch_ends::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::offered_launches::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::default_branch::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(
        crate::engine::launches::scenarios()
            .iter()
            .map(Scenario::cited),
    );
    every.extend(scenarios().iter().map(Scenario::cited));
    every
}

/// The suite's own scenarios.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
        name: "suite: the place scenarios fail a place seam that makes over an existing branch",
        cites: &["106", "83"],
        run: a_lax_place_fails,
        },
        Scenario {
            name: "suite: a scenario that panics is named with its words, and each one after it runs and is named too",
            cites: &["106"],
            run: a_panic_hides_no_scenario,
        },
    ]
}

/// A place seam that admits a make over an existing branch, moving it.
struct LaxPlace(FakePlaceHarness);

impl Place for LaxPlace {
    fn stands(&self, location: &str) -> bool {
        self.0.place.stands(location)
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        self.0.place.location(repository, place)
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.0.git.delete_branch(repository, branch);
        self.0.place.make(repository, revision, branch, location)
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.0.place.take_up(repository, branch, head, location)
    }

    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.0.place.set_aside(repository, branch, to)
    }

    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        self.0.place.ready(place, revision)
    }

    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.0.place.answer(place, words, input, env)
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.0.place.read(place)
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        self.0.place.remove(place)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.0.place.let_go(place)
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        self.0
            .place
            .remove_branch(repository, branch, base, ended_at)
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        self.0.place.unmerged_head(repository, branch, base)
    }

    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        self.0.place.make_checkouts(location, checkouts)
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.0.place.move_checkout(checkout, revision)
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.0.place.remove_checkouts(location, checkouts)
    }
}

impl PlaceHarness for LaxPlace {
    type Seam = LaxPlace;

    fn seam(&self) -> &LaxPlace {
        self
    }

    fn repository(&self) -> (String, String, Revision) {
        self.0.repository()
    }

    fn branch(&self, repository: &str, branch: &str) -> Revision {
        self.0.branch(repository, branch)
    }

    fn commit(&self, place: &PlaceRef) -> Revision {
        self.0.commit(place)
    }

    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        self.0.head(repository, branch)
    }

    fn occupy(&self, location: &str) {
        self.0.occupy(location)
    }

    fn readiness(&self, repository: &str, steps: &[(&str, bool)]) {
        self.0.readiness(repository, steps)
    }

    fn pinned(&self, repository: &str) -> Option<place::Pinned> {
        self.0.pinned(repository)
    }

    fn untracked(&self, place: &PlaceRef, file: &str) {
        self.0.untracked(place, file)
    }

    fn fail_teardown(&self, place: &PlaceRef, step: &str) {
        self.0.fail_teardown(place, step)
    }

    fn apply_to_base(&self, repository: &str, base: &str, commit: &Revision) {
        self.0.apply_to_base(repository, base, commit)
    }

    fn second_repository(&self) -> (String, String, Revision) {
        self.0.second_repository()
    }

    fn in_the_way(&self, checkout: &PlaceRef) -> Revision {
        self.0.in_the_way(checkout)
    }

    fn stands(&self, location: &str) -> bool {
        self.0.stands(location)
    }
}

fn a_lax_place_fails(_: &()) -> Outcome {
    let failed = failures(
        &place::scenarios(),
        || LaxPlace(FakePlaceHarness::default()),
    );
    let citing_83: Vec<&str> = place::scenarios::<LaxPlace>()
        .iter()
        .filter(|scenario| scenario.cites.contains(&"83"))
        .map(|scenario| scenario.name)
        .collect();
    ensure!(
        failed
            .iter()
            .any(|(name, _)| citing_83.contains(&name.as_str())),
        "no scenario citing 83 failed a place that makes over an existing branch: {failed:?}"
    );
    Ok(())
}

fn a_panic_hides_no_scenario(_: &()) -> Outcome {
    let one = |name, run| Scenario {
        name,
        cites: &[],
        run,
    };
    let failed = failures(
        &[
            one("panics", |_: &()| panic!("the place {} stands", 1)),
            one("passes", |_| Ok(())),
            one("fails", |_| Err("not so".into())),
        ],
        || (),
    );
    let due = [
        ("panics", "it panicked: the place 1 stands"),
        ("fails", "not so"),
    ];
    let failed: Vec<(&str, &str)> = failed
        .iter()
        .map(|(name, failure)| (name.as_str(), failure.as_str()))
        .collect();
    ensure_eq!(failed, due, "the scenarios that failed");
    Ok(())
}
