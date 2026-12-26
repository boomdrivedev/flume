//! An act that a stop cuts off, with flume host's own queues: a real flume
//! host is killed while it runs, and another that remembers nothing of it
//! starts over the same stores. The conformance suite's table of the stops
//! runs an engine that has no queue, so this stands here. It is a module of
//! the commands' tests, whose host and merge queue it runs
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated,
//! an-act-is-done-only-after-its-event-is-committed).

use super::*;
use crate::act_limits::{acts, Acted};
use flume_core::drive::LOCAL_DRIVE;

/// How long flume host has to come to what a test waits for.
const WITHIN: Duration = Duration::from_secs(30);

/// Waits until `so`, for at most [`WITHIN`].
fn until(host: &Host, what: &str, so: impl Fn() -> bool) {
    let until = std::time::Instant::now() + WITHIN;
    while !so() {
        assert!(
            std::time::Instant::now() < until,
            "it never came to this: {what}: {}",
            host.flume_host_said()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// How each of `acts` ended, with its words, and that each has ended.
fn ends(acts: &[Acted]) -> Vec<(&str, &str)> {
    let ended = |(id, _, end): &Acted| {
        let end = end.as_ref();
        end.unwrap_or_else(|| panic!("the act {id} has no end"));
    };
    acts.iter().for_each(ended);
    let ends = acts.iter().filter_map(|(_, _, end)| end.as_ref());
    ends.map(|(outcome, words)| (outcome.as_str(), words.as_str()))
        .collect()
}

/// A kill once the merge queue took the branch, with the act's event on
/// record and no end: the next flume host's queue ends the act, and the
/// branch is not given over again. The entry that the place's settle finds
/// in the merge queue's records is written with an act of its own, which
/// asks the merge queue for nothing.
#[test]
fn a_submit_that_ran_is_not_done_again_and_its_end_is_on_record() {
    let host = Host::new("cut-off");
    let repository = repository("cut-off", Some(HOLDING_QUEUE));
    let kinds = kinds_file(&host, true);
    let log = host.scratch.path("queue.log");
    let waits = HoldingQueue::gate(&log);
    let env = [(QUEUE_LOG, &*log.to_string_lossy())];
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &env,
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let id = held_of(&host, &place)["trace"]["trace"]
        .as_str()
        .expect("the place's id")
        .to_string();
    let submits = || {
        let store = host.drives().store(LOCAL_DRIVE);
        acts(&store.events_of(&id).expect("the place's events"), "submit")
    };
    let lines = |of: &str| {
        let record = std::fs::read_to_string(&log).unwrap_or_default();
        record.lines().filter(|line| *line == of).count()
    };

    std::fs::write(&waits, "").expect("what holds the merge queue's answer");
    commit_in(&place, "code.txt");
    host.end_agent(&place, "code", 1);
    until(&host, "the merge queue took the branch", || {
        lines("submit fix/one") > 0
    });
    let begun = submits();
    let flume_host = host.flume_host.borrow_mut().take();
    flume_host.expect("the host's flume host").kill();

    std::fs::remove_file(&waits).expect("the merge queue answers again");
    std::fs::create_dir_all(&host.user).expect("the folder of flume host's socket");
    host.flume_host(&env);
    until(&host, "the place has its submission", || {
        held_of(&host, &place)["submission"]["id"] == "held-fix/one"
    });
    host.until_flume_host_rests(&place, WITHIN);
    assert_eq!(lines("submit fix/one"), 1, "the branches given over");
    let after = submits();
    assert!(
        matches!(&begun[..], [(_, _, None)]),
        "the submits at the kill: {begun:?}"
    );
    assert_eq!(
        ends(&after),
        [
            ("failed", "flume host ended before the act submit did"),
            ("done", "")
        ],
        "the submits after the start"
    );
    assert_eq!(after[0].0, begun[0].0, "the act that ended");
}
