//! The rounds of an origin that a read finds ended since the read before it.

use super::*;
use flume_fakes::FakeClaimStore;

const DRIVE: &str = "local";

fn known(versions: &[&str]) -> Vec<String> {
    versions.iter().map(|version| version.to_string()).collect()
}

fn sent_back(entry: u64, versions: &[&str]) -> RoundRead {
    FakeClaimStore::sent_back("ada", entry, 100, versions, vec![])
}

fn acts(read: &RoundRead) -> Vec<RoundAct> {
    match read {
        RoundRead::Ended { acts, .. } => acts.clone(),
        read => panic!("no round ended: {read:?}"),
    }
}

#[test]
fn a_round_that_ended_with_nothing_newer_is_read_once_from_its_origin() {
    let claims = FakeClaimStore::new();
    let last = sent_back(14, &["a@1"]);
    assert_eq!(
        rounds_ended(&claims, DRIVE, &known(&["a@1"]), last.clone()),
        Ok(RoundsRead {
            ended: vec![acts(&last)],
            waits: vec![],
        })
    );
    assert_eq!(claims.log.count("round_on"), 0);
}

#[test]
fn a_round_that_ended_behind_a_newer_one_that_waits_is_read_by_its_version() {
    let claims = FakeClaimStore::new();
    let hidden = sent_back(14, &["a@1"]);
    claims.answer_on("a@1", hidden.clone());
    claims.propose_in("a@2", 15);
    assert_eq!(
        rounds_ended(
            &claims,
            DRIVE,
            &known(&["a@1"]),
            FakeClaimStore::waiting(&["a@2"])
        ),
        Ok(RoundsRead {
            ended: vec![acts(&hidden)],
            waits: known(&["a@2"]),
        })
    );
}

#[test]
fn two_rounds_that_ended_between_two_reads_are_given_the_older_first() {
    let claims = FakeClaimStore::new();
    let (first, second) = (sent_back(14, &["a@1"]), sent_back(17, &["a@2"]));
    claims.answer_on("a@1", first.clone());
    assert_eq!(
        rounds_ended(&claims, DRIVE, &known(&["a@1"]), second.clone()).map(|read| read.ended),
        Ok(vec![acts(&first), acts(&second)])
    );
}

#[test]
fn one_act_on_two_versions_is_one_act_of_the_round() {
    let claims = FakeClaimStore::new();
    claims.answer_on("a@1", sent_back(14, &["a@1"]));
    claims.answer_on("b@1", sent_back(14, &["b@1"]));
    claims.propose_in("a@2", 15);
    let read = rounds_ended(
        &claims,
        DRIVE,
        &known(&["a@1", "b@1"]),
        FakeClaimStore::waiting(&["a@2"]),
    );
    assert_eq!(
        read.map(|read| read.ended),
        Ok(vec![acts(&sent_back(14, &["a@1", "b@1"]))])
    );
}

/// The round goes on while a version of it waits: one that waited then, one
/// proposed before the act, and a newer draft of one that waited then. The
/// versions of the round are kept together until it ends.
#[test]
fn a_round_goes_on_while_a_version_of_it_waits() {
    let goes_on = |claims: &FakeClaimStore, waits: &[&str], kept: &[&str]| {
        assert_eq!(
            rounds_ended(
                claims,
                DRIVE,
                &known(&["a@1", "b@1"]),
                FakeClaimStore::waiting(waits)
            ),
            Ok(RoundsRead {
                ended: vec![],
                waits: known(kept),
            }),
            "{waits:?} wait"
        );
    };
    let claims = FakeClaimStore::new();
    claims.answer_on("a@1", sent_back(14, &["a@1"]));
    goes_on(&claims, &["b@1"], &["a@1", "b@1"]);

    claims.answer_on("b@1", sent_back(14, &["b@1"]));
    claims.propose_in("c@1", 13);
    goes_on(&claims, &["c@1"], &["a@1", "b@1", "c@1"]);

    claims.answer_on("b@1", FakeClaimStore::waiting(&["b@2"]));
    claims.propose_in("b@2", 15);
    goes_on(&claims, &["b@2"], &["a@1", "b@1", "b@2"]);
}

#[test]
fn a_read_that_could_not_run_gives_its_words_and_no_round() {
    let claims = FakeClaimStore::new();
    let why = "the store cannot be opened";
    let unread = RoundRead::CouldNotRead { reason: why.into() };
    assert_eq!(
        rounds_ended(&claims, DRIVE, &known(&["a@1"]), unread),
        Err(why.into())
    );
    claims.cannot_read(Some(why));
    assert_eq!(
        rounds_ended(
            &claims,
            DRIVE,
            &known(&["a@1"]),
            FakeClaimStore::waiting(&["a@2"])
        ),
        Err(why.into())
    );
}
