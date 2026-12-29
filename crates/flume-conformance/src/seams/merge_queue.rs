//! The merge queue seam's scenarios: submit, withdraw, read, step and inbox
//! (the-merge-queue-seam-submits-and-reads-and-holds-no-wait), where the
//! base lives (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin),
//! a base place's branch opened, closed and submitted by name, its base
//! taken into it, a place's worktree claimed for flume host and its
//! claim released (a-worktree-names-its-one-submitter), and a place's
//! checks formed as one command naming its base
//! (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::a_submission;
use flume_seams::*;

pub trait MergeQueueHarness {
    type Seam: MergeQueue + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// A place whose branch holds a commit its base lacks, and its head.
    fn place(&self) -> (PlaceRef, Revision);

    /// The next submission the merge queue decides fails, naming `words`.
    fn will_fail(&self, words: &str);

    /// The next submission of the place conflicts with its base on
    /// `file`, as a commit to the base touching it would.
    fn will_conflict(&self, place: &PlaceRef, file: &str);

    /// Another branch changing `file`, which the place's branch then
    /// changes too, submitted to the place's base ahead of the place and
    /// held open, so the place's next submission conflicts with it alone:
    /// that submission
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    fn will_conflict_with_entry_ahead(&self, place: &PlaceRef, file: &str) -> Submission;

    /// The next submission, or the next take, stays open until the
    /// scenario has read it.
    fn will_hold(&self);

    /// Whatever the merge queue needs beyond a step until the place's
    /// newest submission is decided; nothing where a step decides it.
    fn until_decided(&self, place: &PlaceRef);

    /// A hand withdraws the place's newest submission.
    fn withdraw(&self, place: &PlaceRef);

    /// The place's work reaches its base inside another branch's landing.
    fn land_elsewhere(&self, place: &PlaceRef);

    /// A hand submits the place's branch, and it stays open.
    fn open_submission(&self, place: &PlaceRef) -> Submission;

    /// The base's current revision lives on a remote, elsewhere than its
    /// local branch, the host's copy holding it there: that revision.
    fn base_elsewhere(&self, repository: &str, base: &str) -> Revision;

    /// A branch of the repository the merge queue lands nothing on, as
    /// one its policy names no table for: its name.
    fn base_unlanded(&self, repository: &str) -> String;

    /// The merge queue cannot be read.
    fn unreadable(&self);

    /// Whether the seam hears the merge queue by a subscription here; one
    /// that does not hears nothing of any branch.
    fn hears(&self) -> bool {
        false
    }

    /// Nothing is heard from now on, as once the subscription ended.
    fn hear_nothing(&self) {}

    /// Another branch the merge queue keeps, not the place's base and
    /// holding a submission of its own, that the merge queue refuses to
    /// read from now on, as one refuses a branch whose policy it can no
    /// longer read: its name.
    fn refuse_another(&self, place: &PlaceRef) -> String;

    /// The revision `branch` of the repository stands at, none where it
    /// has no such branch.
    fn branch_head(&self, repository: &str, branch: &str) -> Option<Revision>;

    /// `file` changed on `branch`, one the merge queue lands on, as work
    /// landed there would change it: the branch's new head.
    fn change_on(&self, repository: &str, branch: &str, file: &str) -> Revision;

    /// `base` moved with a change of its own to `file`, which `branch`
    /// also changed, so the branch's head would conflict with it were it
    /// submitted: the base's new revision.
    fn move_base_against(&self, repository: &str, base: &str, branch: &str, file: &str)
        -> Revision;

    /// `base` moved with a change of its own to `file`, which no branch
    /// opened from it changed: the base's new revision.
    fn move_base(&self, repository: &str, base: &str, file: &str) -> Revision;

    /// Whatever the merge queue needs until the newest take of `base` into
    /// `branch` is decided, a take held open let go among it; nothing
    /// where it is decided already.
    fn until_taken(&self, repository: &str, branch: &str, base: &str);

    /// The branch of the claim the merge queue holds of the place's
    /// worktree, as the merge queue itself records it; none where it holds
    /// none. A claim is taken through the seam from the process the
    /// harness built the seam to claim for, so the scenario claims,
    /// releases and submits the place through the seam alone
    /// (a-worktree-names-its-one-submitter).
    fn worktree_claim(&self, place: &PlaceRef) -> Option<String>;
}

fn found(read: impl Into<ReadAcross>) -> Result<Submission, String> {
    match read.into() {
        ReadAcross {
            read: SubmissionRead::Found { submission },
            passed_over,
        } if passed_over.is_empty() => Ok(submission),
        other => Err(format!("read-submission gave {other:?}")),
    }
}

fn submitted<H: MergeQueueHarness>(
    harness: &H,
    place: &PlaceRef,
    head: &Revision,
) -> Result<Submission, String> {
    let head = SubmitHead::Worktree { head: head.clone() };
    match harness.seam().submit(place, &a_submission(), &head, 0) {
        Submitted::Submitted { submission } => Ok(submission),
        other => Err(format!("submit answered {other:?}")),
    }
}

fn outcomes<H: MergeQueueHarness>(
    harness: &H,
    place: &PlaceRef,
) -> Result<Vec<SubmissionOutcome>, String> {
    Ok(owed(harness, place)?
        .into_iter()
        .map(|owed| owed.outcome)
        .collect())
}

fn owed<H: MergeQueueHarness>(harness: &H, place: &PlaceRef) -> Result<Vec<Owed>, String> {
    match harness.seam().inbox(place) {
        Inbox::Outcomes { outcomes, .. } => Ok(outcomes),
        other => Err(format!("the inbox answered {other:?}")),
    }
}

/// That `branch` alone was passed over, with words.
fn passed_over_alone(passed_over: &[PassedOver], branch: &str) -> Outcome {
    ensure_eq!(
        passed_over
            .iter()
            .map(|over| over.branch.as_str())
            .collect::<Vec<_>>(),
        vec![branch],
        "the branches passed over"
    );
    ensure!(
        passed_over.iter().all(|over| !over.words.trim().is_empty()),
        "a branch passed over with no words: {passed_over:?}"
    );
    Ok(())
}

/// Drives the place's base one round, and on until its newest submission
/// is decided.
fn decided<H: MergeQueueHarness>(harness: &H, place: &PlaceRef) -> Outcome {
    match harness.seam().step(&place.repository, &place.base) {
        Stepped::Stepped | Stepped::MovesOnItsOwn => {}
        other => return Err(format!("step answered {other:?}")),
    }
    harness.until_decided(place);
    Ok(())
}

/// The one outcome the inbox gives, of `submission`: given again by
/// every inbox while it is unconfirmed where it has a key, and once
/// confirmed by it, or given with none, nothing.
fn the_one_outcome<H: MergeQueueHarness>(
    harness: &H,
    place: &PlaceRef,
    submission: &Submission,
) -> Result<SubmissionOutcome, String> {
    let mut first = owed(harness, place)?;
    ensure_eq!(first.len(), 1, "outcomes the inbox gave");
    let given = first.remove(0);
    ensure_eq!(given.submission, submission.id, "the submission it decides");
    if let Some(key) = &given.key {
        ensure_eq!(
            owed(harness, place)?,
            vec![given.clone()],
            "an unconfirmed outcome an inbox gave again"
        );
        ensure_eq!(
            harness.seam().confirm(place, key),
            Confirmed::Confirmed,
            "the outcome confirmed"
        );
    }
    ensure_eq!(
        outcomes(harness, place)?,
        vec![],
        "outcomes an inbox gave again"
    );
    if let Some(key) = &given.key {
        ensure_eq!(
            harness.seam().confirm(place, key),
            Confirmed::Confirmed,
            "the outcome confirmed again"
        );
    }
    Ok(given.outcome)
}

fn two_branches_at_once<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_hold();
    let submission = submitted(harness, &place, &head)?;
    let none = format!("{}-none", place.branch);
    let both = harness
        .seam()
        .read_submissions(&place.repository, &[none.as_str(), place.branch.as_str()]);
    ensure_eq!(both.len(), 2, "the answers for two branches");
    ensure_eq!(
        both[0].read,
        SubmissionRead::None,
        "the branch with nothing"
    );
    ensure_eq!(
        found(both[1].clone())?.id,
        submission.id,
        "the place's branch"
    );
    ensure_eq!(
        found(
            harness
                .seam()
                .read_submission(&place.repository, &place.branch)
        )?
        .id,
        submission.id,
        "the place's branch alone"
    );
    Ok(())
}

// ---- the merge queue seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: MergeQueueHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "merge queue: submit holds no wait, answering once the merge queue holds the submission",
            cites: &["117", "111", "15"],
            run: submit_holds_no_wait::<H>,
        },
        Scenario {
            name: "merge queue: submit carries its priority, and the record gives it with the head",
            cites: &["117"],
            run: submit_carries_its_priority::<H>,
        },
        Scenario {
            name: "merge queue: the inbox gives a landing, with the commit it landed as and the submission it decides, again until the place confirms it and never after",
            cites: &["133", "101", "113", "117"],
            run: inbox_gives_a_landing_once::<H>,
        },
        Scenario {
            name: "merge queue: a failed submission's outcome names the merge queue's words",
            cites: &["133", "117", "112"],
            run: a_failure_names_the_words::<H>,
        },
        Scenario {
            name: "merge queue: a conflict's outcome names the files contested and the base tested against",
            cites: &["133", "112"],
            run: a_conflict_names_the_files::<H>,
        },
        Scenario {
            name: "merge queue: a conflict's outcome names the entries it was contested with",
            cites: &["112", "203"],
            run: a_conflict_names_its_entries::<H>,
        },
        Scenario {
            name: "merge queue: read-entry gives an entry by its id until it is decided",
            cites: &["203"],
            run: read_entry_until_decided::<H>,
        },
        Scenario {
            name: "merge queue: withdraw takes an open entry out, and again changes nothing",
            cites: &["203"],
            run: withdraw_takes_an_open_entry_out::<H>,
        },
        Scenario {
            name: "merge queue: withdraw of a landed entry says it was decided",
            cites: &["203"],
            run: withdraw_of_a_landed_entry::<H>,
        },
        Scenario {
            name: "merge queue: step drives the base's queue one round, or says it moves on its own",
            cites: &["125", "124"],
            run: step_drives_a_round::<H>,
        },
        Scenario {
            name: "merge queue: a withdrawal is read from read-submission, never from the inbox",
            cites: &["99", "133"],
            run: a_withdrawal_is_read_not_delivered::<H>,
        },
        Scenario {
            name: "merge queue: read-submission gives the newest of a branch, whoever made it",
            cites: &["99", "63", "71"],
            run: read_gives_the_newest::<H>,
        },
        Scenario {
            name: "merge queue: what was heard of a branch is what read-submission gives",
            cites: &["99", "124"],
            run: heard_as_read::<H>,
        },
        Scenario {
            name: "merge queue: read-submission asked of two branches at once gives each its own newest, in the order asked, and one of them alone the same",
            cites: &["99"],
            run: two_branches_at_once::<H>,
        },
        Scenario {
            name: "merge queue: landed is said only of that branch's own submission",
            cites: &["101", "63", "S8"],
            run: landed_only_of_that_branch::<H>,
        },
        Scenario {
            name: "merge queue: where the base lives, on a remote where work lands, read with no call, and its revision as the copy holds it",
            cites: &["9", "126", "15"],
            run: the_base_where_it_lands::<H>,
        },
        Scenario {
            name: "merge queue: a base the merge queue lands not is said so, for the core to read at origin",
            cites: &["126", "9"],
            run: a_base_it_lands_not::<H>,
        },
        Scenario {
            name: "merge queue: a branch the merge queue cannot read is passed over with its words, and the place's submission on its base is found, followed and landed past it",
            cites: &["99", "133", "101", "15", "117"],
            run: a_refused_branch_decides_itself_alone::<H>,
        },
        Scenario {
            name: "merge queue: a merge queue that cannot be read says so",
            cites: &["99", "133", "125", "68"],
            run: unreadable_says_so::<H>,
        },
        Scenario {
            name: "merge queue: checks are one command naming the place's own base, formed with no submission",
            cites: &["13", "15", "99"],
            run: checks_name_the_base::<H>,
        },
    ]
}

/// The checks of a place on `main` and of the same place on `train/a`:
/// each one line naming its own base, the two differing only in it, and
/// neither forming a submission of the place's branch or of `train/a`
/// (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
fn checks_name_the_base<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let on_main = PlaceRef {
        base: "main".into(),
        ..place.clone()
    };
    let on_train = PlaceRef {
        base: OPENED.into(),
        ..place.clone()
    };
    let main = harness.seam().checks(&on_main);
    let train = harness.seam().checks(&on_train);
    for (checks, base) in [(&main, "main"), (&train, OPENED)] {
        ensure!(
            !checks.contains('\n'),
            "the checks of a place on {base} are more than one line: {checks:?}"
        );
        ensure!(
            checks.split_whitespace().any(|word| word == base),
            "the checks of a place on {base} name it not: {checks:?}"
        );
    }
    let (main_words, train_words): (Vec<&str>, Vec<&str>) = (
        main.split_whitespace().collect(),
        train.split_whitespace().collect(),
    );
    ensure!(
        main_words.len() == train_words.len()
            && main_words
                .iter()
                .zip(&train_words)
                .all(|(on_main, on_train)| on_main == on_train
                    || (*on_main == "main" && *on_train == OPENED)),
        "the checks differ in more than the base: {main:?} and {train:?}"
    );
    for branch in [place.branch.as_str(), OPENED] {
        ensure!(
            !matches!(
                harness
                    .seam()
                    .read_submission(&place.repository, branch)
                    .read,
                SubmissionRead::Found { .. }
            ),
            "forming the checks submitted {branch}"
        );
    }
    Ok(())
}

fn submit_holds_no_wait<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_hold();
    let submission = submitted(harness, &place, &head)?;
    ensure_eq!(submission.branch, place.branch, "the branch submitted");
    ensure_eq!(submission.target, place.base, "the target");
    ensure!(
        submission.state.open(),
        "submit waited on the verdict: {submission:?}"
    );
    let newest = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure_eq!(newest.id, submission.id, "the newest submission");
    ensure_eq!(
        outcomes(harness, &place)?,
        vec![],
        "outcomes of an undecided submission"
    );
    Ok(())
}

/// A submit's priority and its head, as the merge queue's record of its
/// entry gives them by its branch and by its id
/// (a-submission-carries-its-places-priority).
fn submit_carries_its_priority<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_hold();
    let at = SubmitHead::Worktree { head: head.clone() };
    let submission = match harness.seam().submit(&place, &a_submission(), &at, 7) {
        Submitted::Submitted { submission } => submission,
        other => return Err(format!("submit answered {other:?}")),
    };
    let by_branch = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    let by_id = found(
        harness
            .seam()
            .read_entry(&place.repository, &place.base, &submission.id),
    )?;
    for (entry, by) in [(by_branch, "its branch"), (by_id, "its id")] {
        ensure!(
            (&entry.id, &entry.priority, &entry.head)
                == (&submission.id, &Some(7), &Some(head.clone())),
            "the entry read by {by}, submitted at 7 and {head}: {entry:?}"
        );
    }
    Ok(())
}

fn inbox_gives_a_landing_once<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    let submission = submitted(harness, &place, &head)?;
    decided(harness, &place)?;
    let commit = match the_one_outcome(harness, &place, &submission)? {
        SubmissionOutcome::Landed { commit } => commit,
        other => return Err(format!("a clean submission came to {other:?}")),
    };
    let submission = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure_eq!(
        submission.state,
        SubmissionState::Landed { commit },
        "the submission"
    );
    Ok(())
}

fn a_failure_names_the_words<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_fail("test x failed");
    let submission = submitted(harness, &place, &head)?;
    decided(harness, &place)?;
    match the_one_outcome(harness, &place, &submission)? {
        SubmissionOutcome::Failed { words } => {
            ensure!(words.contains("test x failed"), "the words {words}")
        }
        other => return Err(format!("a failing submission came to {other:?}")),
    }
    let submission = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure!(
        matches!(submission.state, SubmissionState::Failed { .. }),
        "the submission read {submission:?}"
    );
    Ok(())
}

fn a_conflict_names_the_files<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_conflict(&place, "work.rs");
    let submission = submitted(harness, &place, &head)?;
    decided(harness, &place)?;
    match the_one_outcome(harness, &place, &submission)? {
        SubmissionOutcome::Conflict {
            files,
            base,
            words,
            with,
        } => {
            ensure!(
                files.iter().any(|file| file == "work.rs"),
                "the files contested {files:?}"
            );
            ensure!(!base.0.is_empty(), "no base revision named");
            ensure!(!words.trim().is_empty(), "no words");
            ensure!(
                with.is_empty(),
                "a conflict with the base itself named the entries {with:?}"
            );
        }
        other => return Err(format!("a conflicting submission came to {other:?}")),
    }
    Ok(())
}

/// That `with` names the entry `ahead` by its id and what submitted it.
fn names_the_entry(with: &[Contester], ahead: &Submission, of: &str) -> Outcome {
    ensure!(
        with.iter()
            .any(|entry| entry.id == ahead.id && !entry.from.trim().is_empty()),
        "{of} named {with:?}, not the entry #{} ahead with what submitted it",
        ahead.id
    );
    Ok(())
}

/// A submission formed behind an entry it conflicts with: its outcome and
/// its record name that entry by its id and what submitted it
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
fn a_conflict_names_its_entries<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let ahead = harness.will_conflict_with_entry_ahead(&place, "ahead.rs");
    let head = harness
        .branch_head(&place.repository, &place.branch)
        .ok_or("the place's branch is gone")?;
    let submission = submitted(harness, &place, &head)?;
    decided(harness, &place)?;
    match the_one_outcome(harness, &place, &submission)? {
        SubmissionOutcome::Conflict { files, with, .. } => {
            ensure!(
                files.iter().any(|file| file == "ahead.rs"),
                "the files contested {files:?}"
            );
            names_the_entry(&with, &ahead, "the outcome")?;
        }
        other => return Err(format!("a submission behind an entry came to {other:?}")),
    }
    let record = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    match record.state {
        SubmissionState::Conflict { with, .. } => names_the_entry(&with, &ahead, "the record"),
        other => Err(format!("the record of the submission read {other:?}")),
    }
}

/// read-entry of a submission by its id, before and after it is decided,
/// and of an id no entry holds
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
fn read_entry_until_decided<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    let submission = submitted(harness, &place, &head)?;
    let read = |id: &str| {
        harness
            .seam()
            .read_entry(&place.repository, &place.base, id)
    };
    match read(&submission.id) {
        SubmissionRead::Found { submission: entry } => {
            ensure_eq!(entry.id, submission.id, "the entry read");
            ensure_eq!(entry.branch, place.branch, "the entry's branch");
            ensure!(
                entry.state.open(),
                "the entry read {entry:?} before a round"
            );
        }
        other => return Err(format!("read-entry of an open entry gave {other:?}")),
    }
    decided(harness, &place)?;
    let landed = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure!(
        matches!(landed.state, SubmissionState::Landed { .. }),
        "the submission came to {landed:?}"
    );
    match read(&submission.id) {
        SubmissionRead::Found { submission: entry } => {
            ensure_eq!(entry.state, landed.state, "the entry read once landed")
        }
        other => return Err(format!("read-entry of a landed entry gave {other:?}")),
    }
    ensure_eq!(
        read("987654321"),
        SubmissionRead::None,
        "read-entry of an id no entry holds"
    );
    Ok(())
}

/// withdraw of a submission that the queue holds, twice, and the entry read
/// by its id after
/// (the-merge-queue-seam-submits-and-reads-and-holds-no-wait).
fn withdraw_takes_an_open_entry_out<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_hold();
    let submission = submitted(harness, &place, &head)?;
    let seam = harness.seam();
    for ask in ["the first withdraw", "the withdraw again"] {
        ensure_eq!(
            seam.withdraw(&place.repository, &place.base, &submission.id),
            Withdrawal::Withdrawn,
            ask
        );
    }
    let entry = found(seam.read_entry(&place.repository, &place.base, &submission.id))?;
    ensure_eq!(entry.id, submission.id, "the entry read");
    ensure_eq!(entry.state, SubmissionState::Withdrawn, "the entry's state");
    Ok(())
}

/// withdraw of a submission that landed, which stays landed.
fn withdraw_of_a_landed_entry<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    let submission = submitted(harness, &place, &head)?;
    decided(harness, &place)?;
    let seam = harness.seam();
    ensure_eq!(
        seam.withdraw(&place.repository, &place.base, &submission.id),
        Withdrawal::Decided,
        "the withdraw of a landed entry"
    );
    let entry = found(seam.read_entry(&place.repository, &place.base, &submission.id))?;
    let landed = found(seam.read_submission(&place.repository, &place.branch))?;
    ensure!(
        matches!(entry.state, SubmissionState::Landed { .. }),
        "the entry reads {entry:?} after it landed"
    );
    ensure_eq!(entry.state, landed.state, "the entry read by its id");
    Ok(())
}

fn step_drives_a_round<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    ensure!(
        !matches!(
            harness.seam().step(&place.repository, &place.base),
            Stepped::CouldNotRead { .. }
        ),
        "a step of a base with nothing open could not read"
    );
    harness.open_submission(&place);
    decided(harness, &place)?;
    let submission = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure!(
        !submission.state.open(),
        "a submission a round reached reads open: {submission:?}"
    );
    Ok(())
}

fn a_withdrawal_is_read_not_delivered<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    harness.will_hold();
    let submission = submitted(harness, &place, &head)?;
    harness.withdraw(&place);
    ensure_eq!(
        outcomes(harness, &place)?,
        vec![],
        "outcomes of a withdrawal"
    );
    let read = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure_eq!(read.id, submission.id, "the submission withdrawn");
    ensure_eq!(read.state, SubmissionState::Withdrawn, "the submission");
    Ok(())
}

fn read_gives_the_newest<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    ensure_eq!(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
        SubmissionRead::None.into(),
        "a branch never submitted"
    );
    let by_hand = harness.open_submission(&place);
    let submission = found(
        harness
            .seam()
            .read_submission(&place.repository, &place.branch),
    )?;
    ensure_eq!(submission.id, by_hand.id, "the newest submission");
    ensure!(
        submission.state.open(),
        "a hand's open submission read {submission:?}"
    );
    Ok(())
}

/// What was heard of a branch with an open entry, of one landed by a hand
/// and of one submitted nowhere, and then with nothing heard
/// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
fn heard_as_read<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let seam = harness.seam();
    let heard = |branch: &str| seam.heard(&place.repository, &place.base, branch);
    let nowhere = format!("{}-none", place.branch);
    if harness.hears() {
        harness.open_submission(&place);
        for landed in [false, true] {
            if landed {
                decided(harness, &place)?;
            }
            let read = seam.read_submission(&place.repository, &place.branch);
            let state = found(read.clone())?.state;
            ensure_eq!(
                matches!(state, SubmissionState::Landed { .. }),
                landed,
                "whether the entry landed"
            );
            ensure_eq!(heard(&place.branch), Some(read), "what was heard");
        }
        ensure_eq!(
            heard(&nowhere),
            Some(SubmissionRead::None.into()),
            "what was heard of a branch submitted nowhere"
        );
        harness.hear_nothing();
    }
    for branch in [&place.branch, &nowhere] {
        ensure_eq!(heard(branch), None, "what was heard with nothing heard");
    }
    Ok(())
}

fn landed_only_of_that_branch<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    harness.land_elsewhere(&place);
    ensure!(
        !matches!(
            harness
                .seam()
                .read_submission(&place.repository, &place.branch)
                .read,
            SubmissionRead::Found {
                submission: Submission {
                    state: SubmissionState::Landed { .. },
                    ..
                }
            }
        ),
        "work landed inside another branch's landing read as this branch's"
    );
    Ok(())
}

/// Where the base lives, on a remote the merge queue names, read with no
/// call, and its revision as the host's copy holds it there; the merge
/// queue fetches nothing, and the host's fetcher reads the head there
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
fn the_base_where_it_lands<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let elsewhere = harness.base_elsewhere(&place.repository, &place.base);
    ensure!(
        matches!(
            harness.seam().base_lives(&place.repository, &place.base),
            BaseLives::Remote { .. }
        ),
        "the base lives on no remote"
    );
    ensure_eq!(
        harness.seam().base_held(&place.repository, &place.base),
        BaseRevision::At {
            revision: elsewhere
        },
        "the base's revision as the copy holds it"
    );
    Ok(())
}

fn a_base_it_lands_not<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let base = harness.base_unlanded(&place.repository);
    ensure_eq!(
        harness.seam().base_lives(&place.repository, &base),
        BaseLives::Unlanded,
        "a base the merge queue lands not"
    );
    ensure!(
        matches!(
            harness.seam().base_lives(&place.repository, &place.base),
            BaseLives::Remote { .. } | BaseLives::Local
        ),
        "the place's base, which the merge queue lands, lives nowhere"
    );
    Ok(())
}

fn a_refused_branch_decides_itself_alone<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    let ours = submitted(harness, &place, &head)?;
    let other = harness.refuse_another(&place);
    let across = harness
        .seam()
        .read_submission(&place.repository, &place.branch);
    passed_over_alone(&across.passed_over, &other)?;
    let read = found(across.read)?;
    ensure_eq!(
        read.id,
        ours.id,
        format!("the submission read past {other}")
    );
    ensure!(read.state.open(), "the open submission read {read:?}");
    match harness.seam().inbox(&place) {
        Inbox::Outcomes {
            outcomes,
            passed_over,
        } => {
            ensure_eq!(outcomes, vec![], "outcomes of an undecided submission");
            ensure!(
                passed_over.iter().all(|over| over.branch != place.base),
                "the inbox passed over the base: {passed_over:?}"
            );
        }
        other => return Err(format!("the inbox past {other:?}")),
    }
    decided(harness, &place)?;
    let commit = match the_one_outcome(harness, &place, &ours)? {
        SubmissionOutcome::Landed { commit } => commit,
        other => return Err(format!("a clean submission came to {other:?}")),
    };
    let across = harness
        .seam()
        .read_submission(&place.repository, &place.branch);
    passed_over_alone(&across.passed_over, &other)?;
    ensure_eq!(
        found(across.read)?.state,
        SubmissionState::Landed { commit },
        format!("the submission landed past {other}")
    );
    Ok(())
}

fn unreadable_says_so<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    harness.unreadable();
    ensure!(
        matches!(harness.seam().inbox(&place), Inbox::CouldNotRead { .. }),
        "an unreadable inbox was read"
    );
    // A queue that moves only while driven says it could not read; one
    // that moves on its own runs nothing at step, and so has nothing it
    // could fail to read.
    ensure!(
        !matches!(
            harness.seam().step(&place.repository, &place.base),
            Stepped::Stepped
        ),
        "an unreadable queue was stepped"
    );
    ensure!(
        matches!(
            harness
                .seam()
                .read_submission(&place.repository, &place.branch)
                .read,
            SubmissionRead::CouldNotRead { .. }
        ),
        "an unreadable merge queue was read"
    );
    Ok(())
}

// ---- a base place's branch: run over each profile that opens, closes and submits by name ----

/// The scenarios of a base place's branch: opened at its base's revision
/// and closed, an open refused, and a submission of it by name
/// (a-base-places-branch-is-the-merge-queues-to-make-and-close).
pub fn base_place_scenarios<H: MergeQueueHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "merge queue: open makes a branch at its base's current revision, close removes it into the base, and a second close answers it gone",
            cites: &["205", "206"],
            run: open_then_close::<H>,
        },
        Scenario {
            name: "merge queue: open of a branch already present is refused in the merge queue's words, the branch as it was",
            cites: &["205"],
            run: open_refused::<H>,
        },
        Scenario {
            name: "merge queue: a branch submitted by name at its revision, from the repository, is held with no wait and read-submission of it gives it",
            cites: &["99", "117", "203"],
            run: a_submit_by_name::<H>,
        },
        Scenario {
            name: "merge queue: a branch it lands on is forecast clear onto its base while the two merge, then in conflict on the file both changed once the base moves, with no entry ahead and no submission made by either",
            cites: &["210"],
            run: clear_then_in_conflict::<H>,
        },
        Scenario {
            name: "merge queue: a take of the base at its revision into a branch it lands on is answered with the submission it made, the base its branch and the branch its target, with no wait on its verdict",
            cites: &["117", "212"],
            run: a_take_answered_with_no_wait::<H>,
        },
        Scenario {
            name: "merge queue: read-taken gives the take until it reads landed with the commit the branch then stands at, and read-submission of the branch gives none of it",
            cites: &["99", "212"],
            run: a_take_read_until_it_lands::<H>,
        },
        Scenario {
            name: "merge queue: read-taken of a branch it opened and took nothing into gives none",
            cites: &["99", "212"],
            run: nothing_taken::<H>,
        },
    ]
}

/// The branch the scenarios open, beside the place's.
const OPENED: &str = "train/a";

/// A base place on `OPENED` of the place's repository and base, named by
/// a location beside the place's where nothing stands.
fn base_place(place: &PlaceRef) -> PlaceRef {
    PlaceRef {
        repository: place.repository.clone(),
        location: std::path::Path::new(&place.location)
            .with_file_name("train--a")
            .to_string_lossy()
            .into_owned(),
        branch: OPENED.into(),
        base: place.base.clone(),
        drive: "local".into(),
    }
}

/// `OPENED` made from the place's base, at the revision it was made at.
fn opened<H: MergeQueueHarness>(harness: &H, place: &PlaceRef) -> Result<Revision, String> {
    match harness.seam().open(&place.repository, OPENED, &place.base) {
        BranchOpened::Made { revision } => Ok(revision),
        other => Err(format!("open answered {other:?}")),
    }
}

fn open_then_close<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let BaseRevision::At { revision: base } =
        harness.seam().base_held(&place.repository, &place.base)
    else {
        return Err(format!("{} has no revision to open from", place.base));
    };
    ensure_eq!(opened(harness, &place)?, base, "the revision opened at");
    ensure_eq!(
        harness.branch_head(&place.repository, OPENED),
        Some(base),
        "the branch opened"
    );
    ensure_eq!(
        harness.seam().close(&place.repository, OPENED, &place.base),
        BranchClosed::Removed,
        "a close with nothing landed on the branch"
    );
    ensure_eq!(
        harness.branch_head(&place.repository, OPENED),
        None,
        "the branch closed"
    );
    ensure_eq!(
        harness.seam().close(&place.repository, OPENED, &place.base),
        BranchClosed::Gone,
        "a second close"
    );
    Ok(())
}

fn open_refused<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    match harness
        .seam()
        .open(&place.repository, &place.branch, &place.base)
    {
        BranchOpened::Refused { reason } => {
            ensure!(!reason.trim().is_empty(), "an open refused with no words")
        }
        other => return Err(format!("open of a branch present answered {other:?}")),
    }
    ensure_eq!(
        harness.branch_head(&place.repository, &place.branch),
        Some(head),
        "the branch an open was refused"
    );
    Ok(())
}

fn a_submit_by_name<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let revision = opened(harness, &place)?;
    let base_place = base_place(&place);
    harness.will_hold();
    let submission = match harness.seam().submit(
        &base_place,
        &a_submission(),
        &SubmitHead::Branch {
            branch: OPENED.into(),
            revision,
        },
        0,
    ) {
        Submitted::Submitted { submission } => submission,
        other => return Err(format!("submit by name answered {other:?}")),
    };
    ensure_eq!(submission.branch, OPENED, "the branch submitted");
    ensure_eq!(submission.target, place.base, "the target");
    ensure!(
        submission.state.open(),
        "submit by name waited on the verdict: {submission:?}"
    );
    ensure_eq!(
        found(harness.seam().read_submission(&place.repository, OPENED))?.id,
        submission.id,
        "the submission read by its branch"
    );
    Ok(())
}

/// Clear, then in conflict: a forecast of a branch that merges onto its
/// base answers clear with its head and the base's revision, and once the
/// base moves with a change to the file the branch changed, in conflict on
/// that file at the base's new revision, meeting the base itself; neither
/// creates an entry.
fn clear_then_in_conflict<H: MergeQueueHarness>(harness: &H) -> Outcome {
    const FILE: &str = "README.md";
    let (place, _) = harness.place();
    let repository = &place.repository;
    opened(harness, &place)?;
    let head = harness.change_on(repository, OPENED, FILE);
    let BaseRevision::At { revision: base } = harness.seam().base_held(repository, &place.base)
    else {
        return Err(format!("{} has no revision to forecast onto", place.base));
    };
    ensure_eq!(
        harness.seam().forecast(repository, OPENED, &place.base),
        Forecast::Clear {
            head: head.clone(),
            onto: base,
        },
        "the forecast while the two merge"
    );
    let moved = harness.move_base_against(repository, &place.base, OPENED, FILE);
    match harness.seam().forecast(repository, OPENED, &place.base) {
        Forecast::Conflict {
            head: at,
            onto,
            files,
            with,
            words,
            ..
        } => {
            ensure_eq!(at, head, "the head forecast");
            ensure_eq!(onto, moved, "the base's revision forecast onto");
            ensure_eq!(files, vec![FILE.to_string()], "the files contested");
            ensure!(with.is_empty(), "a conflict with the base met {with:?}");
            ensure!(
                words.contains(FILE),
                "the conflict's words name no {FILE}: {words}"
            );
        }
        other => return Err(format!("the forecast once the base moved: {other:?}")),
    }
    ensure_eq!(
        harness.seam().read_submission(repository, OPENED).read,
        SubmissionRead::None,
        "a submission of the branch forecast"
    );
    Ok(())
}

/// The submission a take answered, decided or not; any other answer an
/// error naming it.
fn taken(answer: Submitted) -> Result<Submission, String> {
    match answer {
        Submitted::Submitted { submission } | Submitted::Decided { submission, .. } => {
            Ok(submission)
        }
        other => Err(format!("take answered {other:?}")),
    }
}

/// `OPENED` made from the place's base, the base moved on past it, and
/// the base place on it: the base's new revision.
fn opened_and_behind<H: MergeQueueHarness>(
    harness: &H,
    place: &PlaceRef,
) -> Result<(PlaceRef, Revision), String> {
    opened(harness, place)?;
    let moved = harness.move_base(&place.repository, &place.base, "CHANGELOG.md");
    Ok((base_place(place), moved))
}

/// A take answered with no wait: the base taken at its revision into
/// `OPENED` answers the submission it made, the base its branch and
/// `OPENED` its target, while the merge queue holds it open
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
fn a_take_answered_with_no_wait<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let (bolt, moved) = opened_and_behind(harness, &place)?;
    harness.will_hold();
    let take = taken(harness.seam().take(&bolt, &moved, 0))?;
    ensure_eq!(take.branch, place.base, "the branch a take submits");
    ensure_eq!(take.target, OPENED, "the target of a take");
    ensure!(take.state.open(), "a take waited on its verdict: {take:?}");
    Ok(())
}

/// A take read until it lands: each read of the take gives that
/// submission into `OPENED`, until it reads landed with the commit
/// `OPENED` then stands at, holding the base's revision; read-submission
/// of `OPENED` gives none of it.
fn a_take_read_until_it_lands<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, _) = harness.place();
    let repository = &place.repository;
    let (bolt, moved) = opened_and_behind(harness, &place)?;
    let take = taken(harness.seam().take(&bolt, &moved, 0))?;
    let first = found(harness.seam().read_taken(repository, OPENED, &place.base))?;
    ensure_eq!(first.id, take.id, "the take read first");
    ensure_eq!(first.target, OPENED, "the target read");
    harness.until_taken(repository, OPENED, &place.base);
    let landed = found(harness.seam().read_taken(repository, OPENED, &place.base))?;
    ensure_eq!(landed.id, take.id, "the take read once decided");
    let head = harness
        .branch_head(repository, OPENED)
        .ok_or_else(|| format!("{OPENED} is gone"))?;
    ensure_eq!(
        landed.state,
        SubmissionState::Landed {
            commit: head.clone()
        },
        "the take once decided"
    );
    ensure_eq!(
        harness
            .seam()
            .read_take(repository, OPENED, &place.base, &take.id),
        SubmissionRead::Found { submission: landed },
        "the take read by its id"
    );
    ensure!(
        head != moved,
        "{OPENED} stands at the base's revision itself, merged into nothing"
    );
    match harness.seam().read_submission(repository, OPENED).read {
        SubmissionRead::Found { submission } if submission.id == take.id => {
            return Err(format!(
                "read-submission of {OPENED} gave the take: {submission:?}"
            ))
        }
        SubmissionRead::CouldNotRead { reason } => {
            return Err(format!(
                "read-submission of {OPENED} could not read: {reason}"
            ))
        }
        _ => {}
    }
    Ok(())
}

/// Nothing taken: read-taken of a branch opened from the base, with
/// nothing taken into it, gives none.
fn nothing_taken<H: MergeQueueHarness>(harness: &H) -> Outcome {
    const UNTAKEN: &str = "train/b";
    let (place, _) = harness.place();
    match harness.seam().open(&place.repository, UNTAKEN, &place.base) {
        BranchOpened::Made { .. } => {}
        other => return Err(format!("open of {UNTAKEN} answered {other:?}")),
    }
    ensure_eq!(
        harness
            .seam()
            .read_taken(&place.repository, UNTAKEN, &place.base)
            .read,
        SubmissionRead::None,
        "read-taken of a branch nothing was taken into"
    );
    Ok(())
}

/// The scenarios of a place's worktree claimed for flume host as its one
/// submitter and its claim released (a-worktree-names-its-one-submitter).
pub fn claim_scenarios<H: MergeQueueHarness>() -> Vec<Scenario<H>> {
    vec![Scenario {
        name: "merge queue: a claim stands until its release",
        cites: &["117", "111"],
        run: a_claim_stands_until_its_release::<H>,
    }]
}

/// A place's worktree claimed on its branch, claimed again, then released:
/// each claim taken and held with the place's branch, the release ending
/// it, and a submit of the place after the release taken as one from a
/// worktree no claim names.
fn a_claim_stands_until_its_release<H: MergeQueueHarness>(harness: &H) -> Outcome {
    let (place, head) = harness.place();
    ensure_eq!(
        harness.seam().claim_worktree(&place),
        WorktreeClaimed::Taken,
        "the claim"
    );
    ensure_eq!(
        harness.worktree_claim(&place),
        Some(place.branch.clone()),
        "the claim held with the place's branch"
    );
    ensure_eq!(
        harness.seam().claim_worktree(&place),
        WorktreeClaimed::Taken,
        "the claim asked again"
    );
    ensure_eq!(
        harness.worktree_claim(&place),
        Some(place.branch.clone()),
        "the claim held again"
    );
    ensure_eq!(
        harness.seam().release_worktree(&place),
        WorktreeReleased::Released,
        "the release"
    );
    ensure_eq!(
        harness.worktree_claim(&place),
        None,
        "a claim held after its release"
    );
    harness.will_hold();
    let submission = submitted(harness, &place, &head)?;
    ensure_eq!(
        submission.branch,
        place.branch,
        "the branch submitted after the release"
    );
    Ok(())
}
