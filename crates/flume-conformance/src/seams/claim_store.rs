//! The claim store seam's scenarios: a repository served or refused, the person's
//! round on an origin read once with no wait, the person's sends after a
//! position, a version withdrawn in the name that proposed it, an intent with
//! the claims accepted under it, and the kinds of claims the store keeps
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! a-reader-keeps-its-own-position,
//! the-author-of-a-proposal-withdraws-it,
//! an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
//! The statement's clause list holds no clause of this seam's own, so each
//! cites 105 and 106, a seam bound by its profile and a fake for each seam.

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::collections::BTreeSet;

/// A repository that a scenario asks the store of: its folder and the
/// drive.
pub struct Served {
    pub repository: String,
    pub drive: String,
}

/// A round a harness made on an origin, read on a drive: the versions that
/// wait, or the end and each act as the store should give it in the order
/// it made them. An act's time is its maker's clock, so the harness gives
/// the times it read before and after its acts, and each act's `at` is
/// read between them.
pub struct Made {
    /// The id under which it was proposed.
    pub origin: String,
    pub drive: String,
    pub round: RoundRead,
    pub between: (Seconds, Seconds),
}

/// A send a harness made on a drive after a first send: the first send's
/// entry, and the second send as the store should give it. A send's time
/// is its sender's clock, so the harness gives the times it read before
/// and after the second send, and its `at` is read between them.
pub struct SendMade {
    pub drive: String,
    pub first: u64,
    pub sent: NotesSent,
    pub between: (Seconds, Seconds),
}

/// An intent a harness made on a drive: its name, and what the store
/// should give of it.
pub struct IntentMade {
    pub name: String,
    pub drive: String,
    pub read: IntentRead,
}

pub trait ClaimStoreHarness {
    type Seam: ClaimStore + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// A repository the store serves.
    fn served(&self) -> Served;

    /// A repository the store does not serve.
    fn unserved(&self) -> Served;

    /// One version proposed under an origin, which waits on the person.
    fn waiting(&self) -> Made;

    /// One version proposed under an origin and accepted by ada.
    fn accepted(&self) -> Made;

    /// One version proposed under an origin and sent back by ada, with a
    /// note on its paragraph 3 holding the words "say what a drive is" and
    /// the selected words "a drive".
    fn sent_back(&self) -> Made;

    /// One version proposed under an origin and sent back by ada, and then
    /// another that waits under the same origin: the version sent back, its
    /// round alone, and the version that waits.
    fn sent_back_behind(&self) -> (String, Made, String);

    /// One version proposed under an origin and withdrawn by its author
    /// with a reason.
    fn withdrawn(&self) -> Made;

    /// One version that ada proposed under an origin, which waits.
    fn persons(&self) -> Made;

    /// An origin and a drive whose read cannot run.
    fn unreadable(&self) -> (String, String);

    /// A first send of the person's notes, then ada's send of two notes
    /// on one version proposed under an origin, the second on its
    /// paragraph 3 holding the words "say what a drive is" and the
    /// selected words "a drive".
    fn sent(&self) -> SendMade;

    /// A drive whose sends cannot be read.
    fn unsendable(&self) -> String;

    /// An intent whose words ada accepted, with one claim accepted under
    /// it and one proposed.
    fn intent(&self) -> IntentMade;

    /// An intent that waits, no version of which is accepted.
    fn intent_waiting(&self) -> IntentMade;

    /// A name of an intent and a drive whose intents cannot be read.
    fn intent_unreadable(&self) -> (String, String);

    /// The kinds of claims the harness's store keeps.
    fn kinds(&self) -> Vec<String>;
}

// ---- the claim store: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: ClaimStoreHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "claims: a repository is served",
            cites: &["105", "106"],
            run: a_repository_is_served::<H>,
        },
        Scenario {
            name: "claims: a repository is refused",
            cites: &["105", "106"],
            run: a_repository_is_refused::<H>,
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
            name: "claims: the sends after a position",
            cites: &["105", "106"],
            run: the_sends_after_a_position::<H>,
        },
        Scenario {
            name: "claims: no send after the last entry",
            cites: &["105", "106"],
            run: no_send_after_the_last_entry::<H>,
        },
        Scenario {
            name: "claims: a read of the sends that cannot run",
            cites: &["105", "106"],
            run: a_read_of_the_sends_that_cannot_run::<H>,
        },
        Scenario {
            name: "claims: the kinds of claims",
            cites: &["105", "106"],
            run: the_kinds_of_claims::<H>,
        },
        Scenario {
            name: "claims: an intent and its accepted claims",
            cites: &["105", "106"],
            run: an_intent_and_its_accepted_claims::<H>,
        },
        Scenario {
            name: "claims: an intent with no accepted version",
            cites: &["105", "106"],
            run: an_intent_with_no_accepted_version::<H>,
        },
        Scenario {
            name: "claims: no intent of that name",
            cites: &["105", "106"],
            run: no_intent_of_that_name::<H>,
        },
        Scenario {
            name: "claims: a read of an intent that cannot run",
            cites: &["105", "106"],
            run: a_read_of_an_intent_that_cannot_run::<H>,
        },
        Scenario {
            name: "claims: the entry that proposed a version",
            cites: &["105", "106"],
            run: the_entry_that_proposed_a_version::<H>,
        },
        Scenario {
            name: "claims: a version withdrawn for its author",
            cites: &["105", "106"],
            run: a_version_withdrawn_for_its_author::<H>,
        },
        Scenario {
            name: "claims: a version that is no agent's to withdraw",
            cites: &["105", "106"],
            run: a_version_that_is_no_agents_to_withdraw::<H>,
        },
        Scenario {
            name: "claims: the round on one version",
            cites: &["105", "106"],
            run: the_round_on_one_version::<H>,
        },
        Scenario {
            name: "claims: whether a person noted a version",
            cites: &["105", "106"],
            run: whether_a_person_noted_a_version::<H>,
        },
    ]
}

/// The one version that waits on `made`.
fn the_one_that_waits(made: &Made) -> Result<String, String> {
    match &made.round {
        RoundRead::Waiting { versions } if versions.len() == 1 => Ok(versions[0].clone()),
        round => Err(format!(
            "the harness made no one version waiting: {round:?}"
        )),
    }
}

fn a_version_withdrawn_for_its_author<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let made = harness.waiting();
    let version = the_one_that_waits(&made)?;
    let reason = "The chore cache was dropped.";
    ensure_eq!(
        seam.withdraw(&version, &made.drive, reason),
        VersionWithdrawal::Withdrawn,
        "the withdrawal"
    );
    let read = round_of(harness, &made.origin, &made.drive);
    let RoundRead::Ended {
        end: RoundEnd::Dropped,
        acts,
    } = &read
    else {
        return Err(format!("the round after the withdrawal read {read:?}"));
    };
    let told: Vec<_> = acts
        .iter()
        .map(|act| {
            (
                act.act.as_str(),
                act.person.as_deref(),
                act.reason.as_deref(),
                act.versions.clone(),
            )
        })
        .collect();
    ensure_eq!(
        told,
        vec![("withdrawn", None, Some(reason), vec![version.clone()])],
        "the acts of the round"
    );
    ensure_eq!(
        seam.withdraw(&version, &made.drive, reason),
        VersionWithdrawal::Closed,
        "a second withdrawal"
    );
    ensure_eq!(
        round_of(harness, &made.origin, &made.drive),
        read,
        "the round after the second"
    );
    let (_, drive) = harness.unreadable();
    match seam.withdraw(&version, &drive, reason) {
        VersionWithdrawal::CouldNot { reason } if !reason.trim().is_empty() => Ok(()),
        left => Err(format!("a withdrawal that cannot run gave {left:?}")),
    }
}

fn whether_a_person_noted_a_version<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let made = harness.waiting();
    let version = the_one_that_waits(&made)?;
    ensure_eq!(
        seam.noted(&version, &made.drive),
        Ok(false),
        "a version with no note"
    );
    let sent = harness.sent();
    let note = &sent.sent.notes[0];
    ensure_eq!(
        seam.noted(&format!("{}@{}", note.claim, note.version), &sent.drive),
        Ok(true),
        "a version that ada noted"
    );
    match seam.noted(&version, &harness.unreadable().1) {
        Err(why) if !why.trim().is_empty() => Ok(()),
        read => Err(format!("a read that cannot run gave {read:?}")),
    }
}

fn a_version_that_is_no_agents_to_withdraw<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let made = harness.persons();
    let version = the_one_that_waits(&made)?;
    ensure_eq!(
        seam.withdraw(&version, &made.drive, "The chore cache was dropped."),
        VersionWithdrawal::APersons,
        "the withdrawal of ada's own version"
    );
    read_as_made(harness, made)?;
    let made = harness.accepted();
    let RoundRead::Ended { acts, .. } = &made.round else {
        return Err("the harness made no accept".into());
    };
    let version = acts[0].versions[0].clone();
    ensure_eq!(
        seam.withdraw(&version, &made.drive, "The chore cache was dropped."),
        VersionWithdrawal::Closed,
        "the withdrawal of an accepted version"
    );
    read_as_made(harness, made)
}

fn the_entry_that_proposed_a_version<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let before = match seam.sends(&harness.served().drive, 0) {
        SendsRead::Read { last, .. } => last,
        read => return Err(format!("the sends read {read:?}")),
    };
    let made = harness.waiting();
    let RoundRead::Waiting { versions } = &made.round else {
        return Err("the harness made no version that waits".into());
    };
    let version = versions.first().ok_or("no version waits")?;
    let proposed = seam.proposed_in(version, &made.drive)?;
    ensure!(
        proposed > before,
        "{version} was proposed in entry {proposed}, after entry {before}"
    );
    let missing = seam.proposed_in("no-claim-of-this-name@1", &harness.unreadable().1);
    ensure!(
        missing.is_err_and(|why| !why.trim().is_empty()),
        "a read that cannot run gave an entry, or no words"
    );
    Ok(())
}

fn an_intent_and_its_accepted_claims<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.intent();
    ensure!(
        matches!(&made.read, IntentRead::Read { words: Some(words), claims }
            if !words.text.is_empty() && !words.version.is_empty() && claims.len() == 1),
        "the harness made no intent with words and one accepted claim: {:?}",
        made.read
    );
    ensure_eq!(
        harness.seam().intent(&made.name, &made.drive),
        made.read,
        "the intent"
    );
    Ok(())
}

fn an_intent_with_no_accepted_version<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.intent_waiting();
    ensure!(
        matches!(&made.read, IntentRead::Read { words: None, .. }),
        "the harness made an intent with words: {:?}",
        made.read
    );
    ensure_eq!(
        harness.seam().intent(&made.name, &made.drive),
        made.read,
        "the intent that waits"
    );
    Ok(())
}

fn no_intent_of_that_name<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.intent();
    ensure_eq!(
        harness.seam().intent("no-intent-of-this-name", &made.drive),
        IntentRead::Unknown,
        "a name that no intent has"
    );
    Ok(())
}

fn a_read_of_an_intent_that_cannot_run<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let (name, drive) = harness.intent_unreadable();
    match harness.seam().intent(&name, &drive) {
        IntentRead::CouldNotRead { reason } => {
            ensure!(
                !reason.trim().is_empty(),
                "a read of an intent that could not run, with no words"
            );
            Ok(())
        }
        read => Err(format!("a read of an intent that cannot run read {read:?}")),
    }
}

fn a_repository_is_served<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let served = harness.served();
    let seam = harness.seam();
    ensure_eq!(
        seam.serves(&served.repository, &served.drive),
        Ok(()),
        "whether the repository is served"
    );
    // An older store takes no id, and gives no variable.
    let variables = seam.variables("elb-1");
    ensure!(
        variables.values().all(|value| value == "elb-1"),
        "a variable of an agent holds another id: {variables:?}"
    );
    let origin = seam.origin(&served.repository, &served.drive, "elb-1")?;
    ensure!(
        origin.is_some_and(|origin| origin.ends_with("elb-1")),
        "the repository's origin of an id does not name it"
    );
    Ok(())
}

fn a_repository_is_refused<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let unserved = harness.unserved();
    match harness.seam().serves(&unserved.repository, &unserved.drive) {
        Err(reason) => {
            ensure!(!reason.trim().is_empty(), "a refusal with no words");
            let seam = harness.seam();
            let origin = seam.origin(&unserved.repository, &unserved.drive, "elb-1")?;
            ensure_eq!(origin, None, "the origin where no repository is served");
            Ok(())
        }
        Ok(()) => Err("a repository that the store does not know is served".into()),
    }
}

/// The round on what a place of the served repository proposed under the id
/// `id`, read once by the id and by the origin that the store makes of it.
fn round_of<H: ClaimStoreHarness>(harness: &H, id: &str, drive: &str) -> RoundRead {
    let seam = harness.seam();
    match seam.origin(&harness.served().repository, drive, id) {
        Ok(origin) => seam.round(origin.as_deref().unwrap_or(id), Some(id), drive),
        Err(reason) => RoundRead::CouldNotRead { reason },
    }
}

/// The read of the round `made` once, held to what the harness made.
fn read_as_made<H: ClaimStoreHarness>(harness: &H, made: Made) -> Outcome {
    as_made(round_of(harness, &made.origin, &made.drive), made)
}

/// `read`, a read of the round `made`, held to what the harness made: the
/// versions that wait, or the end and each act, its time between the
/// harness's two readings of its clock.
fn as_made(read: RoundRead, made: Made) -> Outcome {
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

/// The round on a version that waits, that on one sent back while another of
/// its origin waits, and a read that cannot run.
fn the_round_on_one_version<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let (version, made, waits) = harness.sent_back_behind();
    let drive = made.drive.clone();
    let waiting = RoundRead::Waiting {
        versions: vec![waits.clone()],
    };
    ensure_eq!(
        round_of(harness, &made.origin, &drive),
        waiting,
        "the round on the origin"
    );
    ensure_eq!(
        seam.round_on(&waits, &drive),
        waiting,
        "the round on the version that waits"
    );
    as_made(seam.round_on(&version, &drive), made)?;
    let (_, unreadable) = harness.unreadable();
    match seam.round_on(&version, &unreadable) {
        RoundRead::CouldNotRead { reason } if !reason.trim().is_empty() => Ok(()),
        read => Err(format!("a read that cannot run read {read:?}")),
    }
}

fn a_round_that_waits<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.waiting();
    ensure!(
        matches!(&made.round, RoundRead::Waiting { versions } if !versions.is_empty()),
        "the harness made no version that waits"
    );
    read_as_made(harness, made)
}

fn a_round_accepted<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.accepted();
    ensure!(
        matches!(&made.round, RoundRead::Ended { end: RoundEnd::Accepted, acts } if acts.len() == 1),
        "the harness made no accept"
    );
    read_as_made(harness, made)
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
    read_as_made(harness, made)
}

fn a_round_dropped<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.withdrawn();
    ensure!(
        matches!(&made.round, RoundRead::Ended { end: RoundEnd::Dropped, acts } if acts.len() == 1),
        "the harness made no drop"
    );
    read_as_made(harness, made)
}

fn a_read_that_cannot_run<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let (origin, drive) = harness.unreadable();
    match harness.seam().round(&origin, None, &drive) {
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

/// The send `made` as the harness should have made it: ada's two notes on
/// one version proposed under an origin, the second on paragraph 3 with
/// the selected words "a drive".
fn made_as_asked(made: &SendMade) -> Outcome {
    let sent = &made.sent;
    ensure!(
        sent.entry > made.first && sent.person == "ada" && sent.notes.len() == 2,
        "the harness made no send by ada of two notes after {}: {sent:?}",
        made.first
    );
    let origin = sent.notes[0].origin.as_ref();
    ensure!(
        origin.is_some_and(|origin| !origin.is_empty())
            && sent
                .notes
                .iter()
                .all(|note| note.origin.as_ref() == origin && note.person == "ada"),
        "the harness's notes are not ada's on versions of one origin: {sent:?}"
    );
    let note = &sent.notes[1];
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
    Ok(())
}

fn the_sends_after_a_position<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.sent();
    made_as_asked(&made)?;
    let read = harness.seam().sends(&made.drive, made.first);
    let SendsRead::Read { last, sends } = read else {
        return Err(format!("the sends after {} read {read:?}", made.first));
    };
    ensure!(
        last >= made.sent.entry,
        "the last entry {last}, before the send's {}",
        made.sent.entry
    );
    ensure_eq!(sends.len(), 1, "the sends after the first");
    let (from, until) = made.between;
    ensure!(
        (from..=until).contains(&sends[0].at),
        "the send at {}, outside {from}..={until}",
        sends[0].at
    );
    ensure_eq!(
        NotesSent {
            at: made.sent.at,
            ..sends[0].clone()
        },
        made.sent,
        "the send"
    );
    Ok(())
}

fn no_send_after_the_last_entry<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let made = harness.sent();
    let first = harness.seam().sends(&made.drive, 0);
    let SendsRead::Read { last, sends } = first else {
        return Err(format!("the sends after 0 read {first:?}"));
    };
    ensure!(!sends.is_empty(), "no send after 0, where two were made");
    ensure_eq!(
        harness.seam().sends(&made.drive, last),
        SendsRead::Read {
            last,
            sends: vec![]
        },
        "the read after the last entry"
    );
    Ok(())
}

fn a_read_of_the_sends_that_cannot_run<H: ClaimStoreHarness>(harness: &H) -> Outcome {
    let drive = harness.unsendable();
    match harness.seam().sends(&drive, 0) {
        SendsRead::CouldNotRead { reason } => {
            ensure!(
                !reason.trim().is_empty(),
                "a read of the sends that could not run, with no words"
            );
            Ok(())
        }
        read => Err(format!("a read of the sends that cannot run read {read:?}")),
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
