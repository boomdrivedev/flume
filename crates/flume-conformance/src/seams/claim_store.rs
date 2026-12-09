//! The claim store seam's scenarios: an origin named or refused, the person's
//! round on an origin read once with no wait, and the kinds of claims the
//! store keeps (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
//! The statement's clause list holds no clause of this seam's own, so each
//! cites 105 and 106, a seam bound by its profile and a fake for each seam.

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::collections::BTreeSet;

/// The place whose origin a scenario names: the repository's folder, the
/// drive, the place's folder name, and the origin the store should name
/// for it.
pub struct Served {
    pub repository: String,
    pub drive: String,
    pub place: String,
    pub origin: String,
}

/// A round a harness made on an origin, read on a drive: the versions that
/// wait, or the end and each act as the store should give it in the order
/// it made them. An act's time is its maker's clock, so the harness gives
/// the times it read before and after its acts, and each act's `at` is
/// read between them.
pub struct Made {
    pub origin: String,
    pub drive: String,
    pub round: RoundRead,
    pub between: (Seconds, Seconds),
}

pub trait ClaimStoreHarness {
    type Seam: ClaimStore + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// A place of a repository the store serves, and its origin.
    fn served(&self) -> Served;

    /// A place of a repository the store serves none of; its `origin` is
    /// unused.
    fn unserved(&self) -> Served;

    /// One version proposed under an origin, which waits on the person.
    fn waiting(&self) -> Made;

    /// One version proposed under an origin and accepted by ada.
    fn accepted(&self) -> Made;

    /// One version proposed under an origin and sent back by ada, with a
    /// note on its paragraph 3 holding the words "say what a drive is" and
    /// the selected words "a drive".
    fn sent_back(&self) -> Made;

    /// One version proposed under an origin and withdrawn by its author
    /// with a reason.
    fn withdrawn(&self) -> Made;

    /// An origin and a drive whose read cannot run.
    fn unreadable(&self) -> (String, String);

    /// The kinds of claims the harness's store keeps.
    fn kinds(&self) -> Vec<String>;
}

// ---- the claims seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: ClaimStoreHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "claims: an origin is named",
            cites: &["105", "106"],
            run: an_origin_is_named::<H>,
        },
        Scenario {
            name: "claims: an origin is refused",
            cites: &["105", "106"],
            run: an_origin_is_refused::<H>,
        },
        Scenario {
            name: "claims: a round that waits",
            cites: &["105", "106"],
            run: a_round_that_waits::<H>,
        },
        Scenario {
            name: "claims: a round accepted",
            cites: &["105", "106"],
            run: a_round_accepted::<H>,
        },
        Scenario {
            name: "claims: a round sent back with its notes",
            cites: &["105", "106"],
            run: a_round_sent_back_with_its_notes::<H>,
        },
        Scenario {
            name: "claims: a round dropped",
            cites: &["105", "106"],
            run: a_round_dropped::<H>,
        },
        Scenario {
            name: "claims: a read that cannot run",
            cites: &["105", "106"],
            run: a_read_that_cannot_run::<H>,
        },
        Scenario {
            name: "claims: the kinds of claims",
            cites: &["105", "106"],
            run: the_kinds_of_claims::<H>,
        },
    ]
}

fn an_origin_is_named<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let served = harness.served();
    let named = harness
        .seam()
        .origin(&served.repository, &served.drive, &served.place);
    ensure_eq!(named, OriginNamed::Named(served.origin), "the origin named");
    Ok(())
}

fn an_origin_is_refused<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let unserved = harness.unserved();
    match harness
        .seam()
        .origin(&unserved.repository, &unserved.drive, &unserved.place)
    {
        OriginNamed::Refused { reason } => {
            ensure!(!reason.trim().is_empty(), "a refusal with no words");
            Ok(())
        }
        named => Err(format!(
            "a repository the store serves none of named {named:?}"
        )),
    }
}

/// The read of the round `made` once, held to what the harness made: the
/// versions that wait, or the end and each act, its time between the
/// harness's two readings of its clock.
fn read_as_made(seam: &(impl ClaimStore + ?Sized), made: Made) -> Outcome {
    let read = seam.round(&made.origin, &made.drive);
    match (&read, &made.round) {
        (RoundRead::Waiting { versions }, RoundRead::Waiting { versions: due }) => {
            ensure_eq!(versions, due, "the versions that wait");
            Ok(())
        }
        (
            RoundRead::Ended { end, acts },
            RoundRead::Ended {
                end: due,
                acts: owed,
            },
        ) => {
            ensure_eq!(end, due, "the round's end");
            ensure_eq!(acts.len(), owed.len(), "the round's acts");
            let (from, until) = made.between;
            for (act, owed) in acts.iter().zip(owed) {
                ensure!(
                    (from..=until).contains(&act.at),
                    "the act {} at {}, outside {from}..={until}",
                    act.act,
                    act.at
                );
                ensure_eq!(
                    RoundAct {
                        at: owed.at,
                        ..act.clone()
                    },
                    *owed,
                    "the act"
                );
            }
            Ok(())
        }
        _ => Err(format!(
            "the round read {read:?} where {:?} was due",
            made.round
        )),
    }
}

fn a_round_that_waits<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.waiting();
    ensure!(
        matches!(&made.round, RoundRead::Waiting { versions } if !versions.is_empty()),
        "the harness made no version that waits"
    );
    read_as_made(harness.seam(), made)
}

fn a_round_accepted<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.accepted();
    ensure!(
        matches!(&made.round, RoundRead::Ended { end: RoundEnd::Accepted, acts } if acts.len() == 1),
        "the harness made no accept"
    );
    read_as_made(harness.seam(), made)
}

fn a_round_sent_back_with_its_notes<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.sent_back();
    let RoundRead::Ended {
        end: RoundEnd::SentBack,
        acts,
    } = &made.round
    else {
        return Err("the harness made no send back".into());
    };
    ensure!(
        acts.len() == 1
            && acts[0].act == "sent_back"
            && acts[0].person.as_deref() == Some("ada")
            && acts[0].versions.len() == 1,
        "the harness made no one send back by ada of one version: {acts:?}"
    );
    let note = acts[0].notes.first().ok_or("the harness made no note")?;
    ensure!(
        note.paragraph == 3
            && note.words == "say what a drive is"
            && note
                .selected
                .as_ref()
                .map(|selected| selected.words.as_str())
                == Some("a drive"),
        "the harness made no note on paragraph 3 selecting \"a drive\": {note:?}"
    );
    read_as_made(harness.seam(), made)
}

fn a_round_dropped<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.withdrawn();
    ensure!(
        matches!(&made.round, RoundRead::Ended { end: RoundEnd::Dropped, acts } if acts.len() == 1),
        "the harness made no drop"
    );
    read_as_made(harness.seam(), made)
}

fn a_read_that_cannot_run<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let (origin, drive) = harness.unreadable();
    match harness.seam().round(&origin, &drive) {
        RoundRead::CouldNotRead { reason } => {
            ensure!(
                !reason.trim().is_empty(),
                "a read that could not run, with no words"
            );
            Ok(())
        }
        read => Err(format!("a read that cannot run read {read:?}")),
    }
}

fn the_kinds_of_claims<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let kinds = harness.seam().kinds();
    let once: BTreeSet<&String> = kinds.iter().collect();
    ensure_eq!(once.len(), kinds.len(), "each kind once");
    let due = harness.kinds();
    ensure_eq!(
        once,
        due.iter().collect::<BTreeSet<_>>(),
        "the kinds the store keeps"
    );
    Ok(())
}
