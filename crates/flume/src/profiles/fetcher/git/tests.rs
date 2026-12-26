//! The git fetcher over real git on scratch repositories, its clock the
//! test's own, stepped by the test, so the floor is read with no real time
//! (a-gate-test-asserts-no-real-time-bound).

use super::*;
use crate::git::direct;
use crate::git::tests::{cloned, fetched, git, waits_on, Recorded, Release, Scratch};
use flume_seams::Revision;
use std::sync::atomic::{AtomicU64, Ordering};

/// The test's clock, at 1,000 seconds until the test steps it.
fn clock() -> (Arc<AtomicU64>, Clock) {
    let now = Arc::new(AtomicU64::new(1_000));
    let read = now.clone();
    (now, Arc::new(move || read.load(Ordering::SeqCst)))
}

/// The script a remote's `upload-pack` runs first that counts each call
/// in `counter`.
fn counts(counter: &Path) -> String {
    format!("echo call >>'{}'", counter.display())
}

/// The calls `counter` counted.
fn counted(counter: &Path) -> usize {
    std::fs::read_to_string(counter)
        .map(|text| text.lines().count())
        .unwrap_or(0)
}

/// Two commits pushed to the scratch's remote from its work, which the
/// clone has not fetched: the remote's new head.
fn ahead(scratch: &Scratch) -> String {
    let work = scratch.path("work");
    let remote = scratch.path("remote.git");
    for file in ["one.rs", "two.rs"] {
        std::fs::write(work.join(file), "on origin\n").expect("origin's work");
        git(&work, &["add", file]);
        git(&work, &["commit", "--quiet", "-m", file]);
    }
    git(
        &work,
        &["push", "--quiet", &remote.to_string_lossy(), "main"],
    );
    git(&work, &["rev-parse", "HEAD"])
}

/// fetcher-profile's "A launch's head and an act's", "A branch origin
/// lacks" and "A branch origin dropped": a move, a submit and a take read
/// the copy with no call; a launch reads origin's head after one fetch; a
/// branch origin lacks is lacking a floor later after one fetch with no
/// `git ls-remote`; and a branch origin dropped is pruned from the copy.
#[test]
fn a_launch_fetches_and_the_other_acts_read_the_copy() {
    let scratch = Scratch::new("fetcher-acts");
    let counter = scratch.path("counted");
    let (clone, head) = cloned(&scratch, &counts(&counter));
    let remote = scratch.path("remote.git");
    git(&remote, &["branch", "gone", "main"]);
    fetched(Path::new(&clone));
    // The setup's own fetch is no call of the fetcher's.
    std::fs::remove_file(&counter).expect("the setup's count");
    let pushed = ahead(&scratch);
    let recorded = Recorded::on(&scratch.path("state"));
    let (now, clock) = clock();
    let calls = ChildCall::of(recorded.clone());
    let fetcher = GitFetcher::new(&scratch.path("state"), calls, clock);
    for act in [HeadFor::Move, HeadFor::Submit, HeadFor::Take] {
        assert_eq!(
            fetcher.head(&clone, "origin", "main", act),
            RemoteHead::At {
                revision: Revision::new(&head)
            },
            "the copy's main for a {act}"
        );
    }
    assert_eq!(
        counted(&counter),
        0,
        "no call for a move, a submit or a take"
    );
    assert_eq!(
        fetcher.head(&clone, "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new(&pushed)
        },
        "origin's main for a launch"
    );
    assert_eq!(counted(&counter), 1, "one fetch for the launch");
    now.fetch_add(FLOOR, Ordering::SeqCst);
    assert_eq!(
        fetcher.head(&clone, "origin", "trial", HeadFor::Launch),
        RemoteHead::Lacks,
        "a branch origin lacks"
    );
    assert_eq!(counted(&counter), 2, "one fetch more, a floor later");
    assert_eq!(recorded.of("ls-remote"), 0, "no git ls-remote");
    git(&remote, &["branch", "-D", "gone"]);
    assert_eq!(
        fetcher.head(&clone, "origin", "gone", HeadFor::Take),
        RemoteHead::At {
            revision: Revision::new(&head)
        },
        "the copy holds gone until a fetch"
    );
    now.fetch_add(FLOOR, Ordering::SeqCst);
    assert_eq!(
        fetcher.head(&clone, "origin", "gone", HeadFor::Launch),
        RemoteHead::Lacks,
        "a branch origin dropped, pruned from the copy"
    );
    assert_eq!(
        fetcher.head(&clone, "upstream", "main", HeadFor::Launch),
        RemoteHead::NoRemote,
        "a remote the repository lacks"
    );
    assert_eq!(counted(&counter), 3, "no call for a remote it lacks");
}

/// fetcher-profile's "A refused fetch stands for its floor": a launch's
/// head with origin out of reach is refused with git's words and the
/// copy's age, again within the floor with no call, and once origin
/// answers, a floor later, gives origin's head after one call.
#[test]
fn a_refused_fetch_stands_for_its_floor() {
    let scratch = Scratch::new("fetcher-refused");
    let counter = scratch.path("counted");
    let (clone, _) = cloned(&scratch, &counts(&counter));
    let pushed = ahead(&scratch);
    let remote = scratch.path("remote.git");
    let clone_path = Path::new(&clone);
    // A repository that is not there, in the test's own folder, so that the
    // fence of the tests' git lets its upload-pack start and fail.
    let nowhere = scratch.path("nowhere.git");
    git(
        clone_path,
        &["remote", "set-url", "origin", &nowhere.to_string_lossy()],
    );
    let recorded = Recorded::on(&scratch.path("state"));
    let (now, clock) = clock();
    let calls = ChildCall::of(recorded.clone());
    let fetcher = GitFetcher::new(&scratch.path("state"), calls, clock);
    let RemoteHead::Refused { reason: first } =
        fetcher.head(&clone, "origin", "main", HeadFor::Launch)
    else {
        panic!("a fetch from origin out of reach was taken");
    };
    assert!(
        first.contains("the fetch of origin failed") && first.contains("never fetched"),
        "git's words and the copy's age: {first}"
    );
    assert_eq!(recorded.of("fetch"), 1, "one fetch");
    now.fetch_add(FLOOR - 1, Ordering::SeqCst);
    assert_eq!(
        fetcher.head(&clone, "origin", "main", HeadFor::Launch),
        RemoteHead::Refused {
            reason: first.clone()
        },
        "the refusal stands within the floor"
    );
    assert_eq!(recorded.of("fetch"), 1, "no call within the floor");
    git(
        clone_path,
        &["remote", "set-url", "origin", &remote.to_string_lossy()],
    );
    now.fetch_add(1, Ordering::SeqCst);
    assert_eq!(
        fetcher.head(&clone, "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new(&pushed)
        },
        "origin's head a floor later"
    );
    assert_eq!(recorded.of("fetch"), 2, "one call a floor later");
    assert_eq!(
        counted(&counter),
        2,
        "the upload-pack started for the refused fetch and the one a floor later, and none within the floor"
    );
}

/// fetcher-profile's "Two processes launch at once": two fetchers over one
/// state folder read a launch's head at once from an origin whose
/// `upload-pack` waits on the test; origin answers one call, and both
/// heads give its revision.
#[test]
fn a_launch_waits_for_the_fetch_in_flight() {
    let scratch = Scratch::new("fetcher-in-flight");
    let counter = scratch.path("counted");
    let release = Release(scratch.path("go"));
    let (clone, _) = cloned(
        &scratch,
        &format!("{}\n{}", counts(&counter), waits_on(&release)),
    );
    let pushed = ahead(&scratch);
    let state = scratch.path("state");
    let (_, clock) = clock();
    let launches: Vec<_> = (0..2)
        .map(|_| {
            let fetcher = GitFetcher::new(&state, direct(&state), clock.clone());
            let clone = clone.clone();
            std::thread::spawn(move || fetcher.head(&clone, "origin", "main", HeadFor::Launch))
        })
        .collect();
    while counted(&counter) == 0 {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    release.go();
    for launch in launches {
        assert_eq!(
            launch.join().expect("the launch's head"),
            RemoteHead::At {
                revision: Revision::new(&pushed)
            }
        );
    }
    assert_eq!(counted(&counter), 1, "origin answered one call");
}

/// fetcher-profile's "The copy after a launch": no copy before any launch;
/// origin's begun at 1,000 with no refusal after a launch's fetch at 1,000
/// on the fetcher's clock; and the same times with the refusal's words
/// after a refused fetch a floor later.
#[test]
fn the_git_fetchers_copies_are_its_record() {
    let scratch = Scratch::new("fetcher-copies");
    let (clone, _) = cloned(&scratch, ":");
    let state = scratch.path("state");
    let (now, clock) = clock();
    let fetcher = GitFetcher::new(&state, direct(&state), clock);
    assert_eq!(
        fetcher.copies(&clone),
        CopiesRead::Read { copies: vec![] },
        "no copy before a launch"
    );
    fetcher.head(&clone, "origin", "main", HeadFor::Launch);
    let fetched = RemoteCopy {
        remote: "origin".into(),
        began: Some(rfc3339_of(1_000)),
        ended: Some(rfc3339_of(1_000)),
        refused: None,
    };
    assert_eq!(
        fetcher.copies(&clone),
        CopiesRead::Read {
            copies: vec![fetched.clone()]
        },
        "the copy of the launch's fetch"
    );
    git(
        Path::new(&clone),
        &["remote", "set-url", "origin", "/nowhere/remote.git"],
    );
    now.fetch_add(FLOOR, Ordering::SeqCst);
    let RemoteHead::Refused { .. } = fetcher.head(&clone, "origin", "main", HeadFor::Launch) else {
        panic!("a fetch from origin out of reach was taken");
    };
    let CopiesRead::Read { copies } = fetcher.copies(&clone) else {
        panic!("the copies could not be read");
    };
    let [copy] = copies.as_slice() else {
        panic!("the copies after the refusal: {copies:?}");
    };
    assert_eq!(
        (&copy.began, &copy.ended),
        (&fetched.began, &fetched.ended),
        "the same times"
    );
    assert!(
        copy.refused
            .as_deref()
            .is_some_and(|words| words.contains("the fetch of origin failed")),
        "the refusal's words: {copy:?}"
    );
}

/// The record of the default branch is the launch's one fetch: a record
/// of a copy with no `origin/HEAD` sets it, and a launch's head within the
/// floor joins that fetch with no call; with origin out of reach a floor
/// later the record is refused, naming the command that records it.
#[test]
fn a_record_joins_the_launchs_fetch() {
    let scratch = Scratch::new("fetcher-record");
    let counter = scratch.path("counted");
    let (clone, head) = cloned(&scratch, &counts(&counter));
    let clone_path = Path::new(&clone);
    git(clone_path, &["remote", "set-head", "origin", "--delete"]);
    let state = scratch.path("state");
    let (now, clock) = clock();
    let fetcher = GitFetcher::new(&state, direct(&state), clock);
    assert!(
        Reader::at(&clone).default_branch().is_err(),
        "no origin/HEAD"
    );
    assert_eq!(fetcher.record_default_branch(&clone), Ok(()));
    assert_eq!(
        Reader::at(&clone).default_branch(),
        Ok("main".to_string()),
        "origin/HEAD set by the fetch"
    );
    assert_eq!(
        fetcher.head(&clone, "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new(&head)
        }
    );
    assert_eq!(counted(&counter), 1, "one call for the record and the head");
    git(clone_path, &["remote", "set-head", "origin", "--delete"]);
    // A repository that is not there, in the test's own folder, so that the
    // fence of the tests' git lets its upload-pack start and fail.
    let nowhere = scratch.path("nowhere.git");
    git(
        clone_path,
        &["remote", "set-url", "origin", &nowhere.to_string_lossy()],
    );
    now.fetch_add(FLOOR, Ordering::SeqCst);
    let refused = fetcher
        .record_default_branch(&clone)
        .expect_err("a record with origin out of reach");
    assert!(
        refused.contains("the fetch of origin failed")
            && refused.contains("remote set-head origin"),
        "git's words and the command: {refused}"
    );
    assert!(Reader::at(&clone).default_branch().is_err(), "still unset");
}
