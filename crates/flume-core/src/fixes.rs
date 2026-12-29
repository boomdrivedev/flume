//! A base place's fixes. When a base place's kind names the kind its
//! fixes run as, a forecast of its branch in conflict with its base, or a
//! failed or conflicting submission of it, launches a place of that kind
//! on its branch. The launch runs inside the settle that reads it, with no
//! caller's word
//! (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
//! The fix is written onto the base place by compare-and-set before it
//! is launched: its number, name, place, cause and when. So a settle that
//! finds one written with no place standing for it launches it. A launch
//! refused because the fix's place now stands takes that place as the
//! fix (every-act-of-flume-is-safe-to-repeat). Each forecast, by its head
//! and base's revision, and each submission is acted on once. While a fix
//! is live, nothing is forecast or launched. Every fix, a refused launch
//! among them, counts toward its kind's bound, which is flume's default
//! for a stage's when the kind gives none. Past the bound, the base place
//! waits on its caller with what was found. A fix is its base place's: it
//! runs on its branch and in its drive, of the identity its launch
//! resolved, named `<base place's name>-<n>`, at its priority, serving the
//! intent its launch named, and delivering to its recipients. Its launch
//! names no stream: the fix takes its stream by the host's order, the
//! selectors for its own repository and kind, else its drive's own, else
//! `default`, never its base place's
//! (each-place-runs-in-one-stream-that-the-host-declares). Its brief
//! is one line saying what it is for, over the merge queue's words whole.
//! The fix's own settle writes how it ended onto its base place before it
//! is tidied. So a fix's end is never lost, and every fix written live
//! whose place does not stand is one not yet launched. flume decides
//! nothing of what a fix does: its kind decides, and the merge queue's
//! words.
//!
//! flume acts on the entries the merge queue's conflict names, read whole
//! (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with,
//! flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now). A
//! conflict that names no entry met the base itself, and its fix takes the
//! base at once. One that names entries has the base place wait on them,
//! on the place, whichever of a submission, a take or a forecast found
//! it. Each settle reads each named entry by its id, and nothing else of
//! the queue, while no fix, take or place on its branch may move the
//! branch. Once each is decided and one landed, the fix takes the base at
//! the revision the host's copy holds each landing at, its brief naming
//! the entries and that revision; where the branch's head holds each of
//! those landings already, or the revision a take's conflict was found
//! at, no fix runs and the base place waits on its caller's retry.
//! Where none landed, the base place waits on its caller, and a forecast's
//! wait ends, so the next settle forecasts again. flume submits nothing on
//! its own
//! (a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry,
//! a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).

use crate::base::base_place;
use crate::joined::SharedState;
use crate::launch::and_list;
use crate::machine::asks::merges::{FixOver, FixRefused, WaitLanded, WaitUnlanded};
use crate::machine::turn::fix_place;
use crate::Engine;
use flume_seams::limits::PlaceName;
use flume_seams::*;

/// What launches a base place's fix: its cause, what was found as the
/// base place's wait gives it, the fix's brief, and the base's revision
/// it was found against, which the fix holds and the kind's bound counts
/// by, none where it was unread
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub cause: FixCause,
    /// What was found, with the merge queue's words.
    pub said: String,
    /// One line saying what the fix is for, a blank line, and the merge
    /// queue's words whole.
    pub brief: String,
    pub onto: Option<Revision>,
}

impl Found {
    /// A forecast of `place`'s branch in conflict with its base on
    /// `files` at `onto`, the head `head`.
    pub(crate) fn forecast(
        place: &PlaceRecord,
        head: &Revision,
        onto: &Revision,
        files: &[String],
        words: &str,
    ) -> Found {
        Found {
            cause: FixCause::Forecast {
                head: head.clone(),
                onto: onto.clone(),
            },
            said: format!("the merge queue forecast a conflict with its base: {words}"),
            brief: brief(&forecast_line(place, onto, files), words),
            onto: Some(onto.clone()),
        }
    }

    /// The failed or conflicting submission `submission` of `place`, as
    /// its verdict gives it, at the base's revision `onto` where it is
    /// known: the revision a conflict was tested against, or the one the
    /// host's copy held as a failure was read; none for any other verdict.
    pub(crate) fn submission(
        place: &PlaceRecord,
        submission: &str,
        verdict: &Verdict,
        onto: Option<&Revision>,
    ) -> Option<Found> {
        match verdict {
            Verdict::Failed { words } => Some(Found {
                cause: FixCause::Failed {
                    submission: submission.into(),
                },
                said: format!("the submission failed: {words}"),
                brief: brief(&failed_line(place), words),
                onto: onto.cloned(),
            }),
            Verdict::Conflict { files, words } => Some(Found {
                cause: FixCause::Conflicted {
                    submission: submission.into(),
                },
                said: format!("the submission conflicted with its base: {words}"),
                brief: brief(&conflicted_line(place, onto, files), words),
                onto: onto.cloned(),
            }),
            _ => None,
        }
    }

    /// The take `take` of `place`'s base into its branch that conflicted
    /// or failed, `submission` by the merge queue's id, as its verdict
    /// gives it, at the base's revision `onto` where it is known: the
    /// revision the merge queue tested against for a conflict, else the
    /// one the take took; none for any other verdict.
    pub(crate) fn take(
        place: &PlaceRecord,
        take: u32,
        submission: &str,
        verdict: &Verdict,
        onto: Option<&Revision>,
    ) -> Option<Found> {
        let base = &place.base;
        match verdict {
            Verdict::Failed { words } => Some(Found {
                cause: FixCause::TakeFailed {
                    submission: submission.into(),
                },
                said: format!("take {take} of {base} failed: {words}"),
                brief: brief(&take_failed_line(place, onto), words),
                onto: onto.cloned(),
            }),
            Verdict::Conflict { files, words } => Some(Found {
                cause: FixCause::TakeConflicted {
                    submission: submission.into(),
                },
                said: format!("take {take} of {base} conflicted: {words}"),
                brief: brief(&take_conflicted_line(place, onto, files), words),
                onto: onto.cloned(),
            }),
            _ => None,
        }
    }

    /// The fix of a conflict whose wait on the entries it named ended with
    /// `landed` among them on the base: it takes the base at `onto`, the
    /// revision the host's copy holds each landing at, its cause what
    /// found the conflict, its brief naming those entries and that
    /// revision over the merge queue's words
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    pub(crate) fn landed(
        place: &PlaceRecord,
        wait: &ContestedHeld,
        onto: &Revision,
        landed: &[Contester],
    ) -> Found {
        let entries = entries_named(landed);
        let what = found_by(&wait.cause);
        Found {
            cause: wait.cause.clone(),
            said: format!(
                "{what} conflicted with {entries}, which {} holds at {onto}: {}",
                place.base, wait.words
            ),
            brief: brief(
                &landed_line(place, &wait.cause, onto, &wait.files, &entries),
                &wait.words,
            ),
            onto: Some(onto.clone()),
        }
    }

    /// What found the fix `cause` names, read again from the base place's
    /// held state for a fix written and never launched, or a take's fix
    /// that waited for the places on its branch: the forecast it holds
    /// where it is that cause's, else the submission's verdict, or the
    /// take's for a take's cause, at the revision the fix of that cause
    /// holds, else the take's or the forecast's; the merge queue's words
    /// none where none of them holds them now.
    pub(crate) fn again(held: &HeldState, cause: &FixCause) -> Found {
        let place = &held.place;
        let held_onto = held
            .fixes
            .iter()
            .find(|fix| fix.cause == *cause)
            .and_then(|fix| fix.onto.clone());
        match cause {
            FixCause::TakeConflicted { submission } | FixCause::TakeFailed { submission } => {
                let take = &held.take;
                let verdict = match (&take.verdict, cause) {
                    (Some(verdict @ Verdict::Failed { .. }), FixCause::TakeFailed { .. })
                    | (Some(verdict @ Verdict::Conflict { .. }), FixCause::TakeConflicted { .. }) => {
                        verdict.clone()
                    }
                    (_, FixCause::TakeFailed { .. }) => Verdict::Failed {
                        words: String::new(),
                    },
                    _ => Verdict::Conflict {
                        files: vec![],
                        words: String::new(),
                    },
                };
                let onto = held_onto.or_else(|| take.revision.clone());
                Found::take(place, take.takes, submission, &verdict, onto.as_ref()).unwrap_or_else(
                    || Found {
                        cause: cause.clone(),
                        said: String::new(),
                        brief: String::new(),
                        onto,
                    },
                )
            }
            FixCause::Forecast { head, onto } => {
                match held.forecast.as_ref().map(|at| &at.forecast) {
                    Some(Forecast::Conflict {
                        head: at,
                        onto: on,
                        files,
                        words,
                        ..
                    }) if at == head && on == onto => {
                        Found::forecast(place, head, onto, files, words)
                    }
                    _ => Found::forecast(place, head, onto, &[], ""),
                }
            }
            FixCause::Failed { submission } | FixCause::Conflicted { submission } => {
                let verdict = match (&held.submission.verdict, cause) {
                    (Some(verdict @ Verdict::Failed { .. }), FixCause::Failed { .. })
                    | (Some(verdict @ Verdict::Conflict { .. }), FixCause::Conflicted { .. }) => {
                        verdict.clone()
                    }
                    (_, FixCause::Failed { .. }) => Verdict::Failed {
                        words: String::new(),
                    },
                    _ => Verdict::Conflict {
                        files: vec![],
                        words: String::new(),
                    },
                };
                Found::submission(place, submission, &verdict, held_onto.as_ref()).unwrap_or_else(
                    || Found {
                        cause: cause.clone(),
                        said: String::new(),
                        brief: String::new(),
                        onto: held_onto.clone(),
                    },
                )
            }
        }
    }
}

/// A fix's brief: the line saying what it is for, a blank line, and the
/// merge queue's words whole, unrewritten.
fn brief(line: &str, words: &str) -> String {
    if words.trim().is_empty() {
        return line.to_string();
    }
    format!("{line}\n\n{words}")
}

/// The files contested as a sentence names them.
fn files_named(files: &[String]) -> String {
    if files.is_empty() {
        return "the files the merge queue names".into();
    }
    and_list(files.to_vec())
}

/// The first line of a forecast conflict's fix: take the base's revision
/// in by a merge, before anything else.
pub(crate) fn forecast_line(place: &PlaceRecord, onto: &Revision, files: &[String]) -> String {
    format!(
        "Take {} at {onto} into {}, which the merge queue forecast to conflict with it on {}: merge that revision in and commit it, resolving the files contested, before anything else.",
        place.base,
        place.branch,
        files_named(files)
    )
}

/// The first line of a conflicting submission's fix, at the base's
/// revision the merge queue tested against where it is known.
pub(crate) fn conflicted_line(
    place: &PlaceRecord,
    onto: Option<&Revision>,
    files: &[String],
) -> String {
    let at = onto.map(|onto| format!(" at {onto}")).unwrap_or_default();
    format!(
        "Take {}{at} into {}, whose submission conflicted with it on {}: merge that revision in and commit it, resolving the files contested, before anything else.",
        place.base,
        place.branch,
        files_named(files)
    )
}

/// The first line of the fix of a conflict, found by what `cause` names,
/// whose entries `entries` have landed on the base since: take the base in
/// at `onto`, the revision that holds them, resolving the files contested,
/// before anything else.
pub(crate) fn landed_line(
    place: &PlaceRecord,
    cause: &FixCause,
    onto: &Revision,
    files: &[String],
    entries: &str,
) -> String {
    let what = found_by(cause);
    format!(
        "Take {base} at {onto} into {branch}: {what} conflicted on {} with {entries}, which {base} holds at {onto}. Merge that revision in and commit it, resolving the files contested, before anything else.",
        files_named(files),
        base = place.base,
        branch = place.branch,
    )
}

/// What found a conflict, as the words of its wait's end name it.
pub(crate) fn found_by(cause: &FixCause) -> &'static str {
    match cause {
        FixCause::TakeConflicted { .. } | FixCause::TakeFailed { .. } => "its take",
        FixCause::Forecast { .. } => "its forecast",
        FixCause::Conflicted { .. } | FixCause::Failed { .. } => "its submission",
    }
}

/// The entries a conflict named, as a sentence names them.
pub(crate) fn entries_named(entries: &[Contester]) -> String {
    and_list(entries.iter().map(Contester::named).collect())
}

/// The first line of a failed submission's fix.
pub(crate) fn failed_line(place: &PlaceRecord) -> String {
    format!(
        "Make {} pass the checks of {} that failed on its submission.",
        place.branch, place.base
    )
}

/// The first line of the fix of a take in conflict: merge the base's
/// revision the merge queue tested against into the branch and commit
/// it, resolving the files contested, before anything else.
pub(crate) fn take_conflicted_line(
    place: &PlaceRecord,
    onto: Option<&Revision>,
    files: &[String],
) -> String {
    let at = onto.map(|onto| format!(" at {onto}")).unwrap_or_default();
    format!(
        "Merge {base}{at} into {branch} and commit it, resolving {}, before anything else: the merge queue's take of {base} into {branch} conflicted on them.",
        files_named(files),
        base = place.base,
        branch = place.branch,
    )
}

/// The first line of the fix of a failed take: merge the base in and
/// make the branch pass the checks that failed when the merge queue took
/// it in.
pub(crate) fn take_failed_line(place: &PlaceRecord, onto: Option<&Revision>) -> String {
    let at = onto.map(|onto| format!(" at {onto}")).unwrap_or_default();
    format!(
        "Merge {base}{at} into {branch} and make it pass the checks that failed when the merge queue took {base} in.",
        base = place.base,
        branch = place.branch,
    )
}

/// A fix's cause as a few words name it, in a base place's wait and the
/// person's form of status.
pub fn cause_words(cause: &FixCause) -> &'static str {
    match cause {
        FixCause::Forecast { .. } => "a forecast conflict",
        FixCause::Failed { .. } => "a failed submission",
        FixCause::Conflicted { .. } => "a conflicting submission",
        FixCause::TakeConflicted { .. } => "a conflicting take",
        FixCause::TakeFailed { .. } => "a failed take",
    }
}

/// The fix `found` launches decided in the base place's held state, in the
/// write that holds what found it: nothing where a fix of the same cause
/// was launched, or one is live, which leaves the base place waiting on
/// it; past the kind's bound, `limit` where it gives none, counted among
/// the fixes launched against the base's revision `found` holds, every
/// fix where it holds none, the base place waits on its caller with what
/// was found and the bound spent; and otherwise the fix written live, its
/// number the next from 1, named `<name>-<n>`, at the place `place_of`
/// gives that name, with its cause, `now` and the revision it was launched
/// against, the base place's wait cleared. Gives the fix's number to
/// launch
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
pub(crate) fn decide(
    held: &mut HeldState,
    found: &Found,
    limit: u32,
    now: Seconds,
    place_of: &dyn Fn(&str) -> PlaceId,
) -> Option<u32> {
    if held.fixes.iter().any(|fix| fix.cause == found.cause) {
        return None;
    }
    if held.fixes.iter().any(|fix| fix.ended == FixEnded::Live) {
        return None;
    }
    let allowed = held.place.kind.fix_limit.unwrap_or(limit);
    let against = held
        .fixes
        .iter()
        .filter(|fix| found.onto.is_none() || fix.onto == found.onto)
        .count();
    let count = u32::try_from(against).unwrap_or(u32::MAX);
    if count >= allowed {
        let spent = match count {
            1 => "Its kind's 1 fix was launched, as many as it allows".to_string(),
            n => format!("Its kind's {n} fixes were launched, as many as it allows"),
        };
        held.submission.waiting = Some(format!("{}. {spent}", found.said));
        return None;
    }
    let number = u32::try_from(held.fixes.len())
        .unwrap_or(u32::MAX)
        .saturating_add(1);
    let fixes = held.place.fixes_as.as_ref();
    let kind = fixes.map_or(&held.place.kind.name, |fixes| &fixes.identity.name);
    // Looked up by what comes out here, so two bases with long names have
    // fixes of two names.
    let name = match PlaceName::made(kind, &format!("{}-{number}", held.place.name)) {
        Ok(name) => name.as_str().to_string(),
        Err(why) => {
            held.submission.waiting = Some(format!("{}. {why}", found.said));
            return None;
        }
    };
    held.fixes.push(BaseFix {
        number,
        place: place_of(&name),
        name,
        cause: found.cause.clone(),
        launched: now,
        onto: found.onto.clone(),
        ended: FixEnded::Live,
    });
    held.submission.waiting = None;
    Some(number)
}

/// Where the fixes of a base place are made, read before a decision that
/// names one: a profile's location of a place ends with the place's short
/// name, `<kind>--<name>`, so what stands before the name is the same for
/// each fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FixPlaces {
    /// The location of a fix, up to its name.
    pub before: String,
}

impl FixPlaces {
    /// The place of the fix named `name`.
    pub(crate) fn of(&self, name: &str) -> PlaceId {
        PlaceId::new(format!("{}{name}", self.before))
    }
}

/// The place of `every`, one reading of the places, that stands as the
/// base place `base`'s fix `number`, a tidied document aside.
pub(crate) fn fix_standing_in<'a>(
    every: impl IntoIterator<Item = &'a SharedState>,
    base: &PlaceId,
    number: u32,
) -> Option<PlaceId> {
    every
        .into_iter()
        .find(|held| {
            !matches!(held.phase, Phase::Tidied { .. })
                && held
                    .place
                    .fix_of
                    .as_ref()
                    .is_some_and(|of| of.place == *base && of.number == number)
        })
        .map(|held| held.place.id.clone())
}

impl Engine {
    /// Where a fix of the base place `held` is made, by its name, as its
    /// place profile gives the location of a place of the kind its fixes
    /// run as; the place's short name where none can be found, whose
    /// launch is then refused naming why.
    pub(crate) fn fix_place_of(&self, held: &HeldState) -> FixPlaces {
        let kind = held
            .place
            .fixes_as
            .as_ref()
            .map(|fixes| fixes.identity.name.clone())
            .unwrap_or_default();
        let short = format!("{kind}--");
        let located = self
            .bound(&held.place)
            .ok()
            .and_then(|bound| bound.place.location(&held.place.repository, &short).ok());
        FixPlaces {
            before: located.unwrap_or(short),
        }
    }

    /// The settle's read of a base place's wait on the entries its
    /// conflict named, at each settle after its take is read and before
    /// its forecast, and at once as the wait is held: nothing while a fix
    /// of its is live, a take of its branch is open or a place on its
    /// branch is being made or live, since each may move its branch; and
    /// otherwise each named entry read by its id from the merge queue's
    /// queue that holds it, with no call to a remote, nothing written
    /// while one is still in the queue or could not be read. Once each is
    /// decided: where one landed, the base's revision as the host's copy
    /// holds it, once it holds each landing on the base, taken by the fix
    /// its kind names, decided by compare-and-set in the write that ends
    /// the wait, or no fix where the branch's head holds each of those
    /// landings already, wherever the base stands, or, for a take's
    /// conflict, the revision it was found at, the base place then waiting
    /// on its caller's retry, and the next settle asking again where that
    /// head could not be read; where
    /// none landed, the base place waiting on its caller, a forecast's
    /// wait ending with no words
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
    /// a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry,
    /// a-host-fetches-only-for-an-act-even-under-load).
    pub(crate) fn contested(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        let Some(wait) = held.contested.clone() else {
            return;
        };
        if held.phase != Phase::Live || !base_place(&place.kind) {
            return;
        }
        if self.live_fix(id, &held) || held.take.open() || !self.on_branch(place).is_empty() {
            return;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return;
        };
        let mut landed = vec![];
        let mut commits = vec![];
        for entry in &wait.with {
            match queue.read_entry(&place.repository, &wait.queue, &entry.id) {
                SubmissionRead::Found { submission } => match submission.state {
                    SubmissionState::Landed { commit } => {
                        landed.push(entry.clone());
                        commits.push(commit);
                    }
                    // Each has left the queue unlanded.
                    SubmissionState::Failed { .. }
                    | SubmissionState::Conflict { .. }
                    | SubmissionState::Withdrawn => {}
                    SubmissionState::Waiting
                    | SubmissionState::UnderTest
                    | SubmissionState::Held { .. } => return,
                },
                // A record the merge queue no longer keeps has left it.
                SubmissionRead::None => {}
                SubmissionRead::CouldNotRead { .. } => return,
            }
        }
        let what = found_by(&wait.cause);
        if landed.is_empty() {
            let words = match &wait.cause {
                FixCause::Forecast { .. } => None,
                FixCause::TakeConflicted { .. } | FixCause::TakeFailed { .. } => Some(format!(
                    "take {} of {} conflicted with {}, which left the merge queue unlanded: {}",
                    held.take.takes,
                    place.base,
                    entries_named(&wait.with),
                    wait.words
                )),
                FixCause::Conflicted { .. } | FixCause::Failed { .. } => Some(format!(
                    "{what} conflicted with {}, which left the merge queue unlanded, so it waits on its caller's retry of its submission: {}",
                    entries_named(&wait.with),
                    wait.words
                )),
            };
            self.ask(id, WaitUnlanded { wait, words });
            return;
        }
        let Some(revision) = self.base_as_held(place) else {
            return;
        };
        // A wait on the base's queue takes the base once the host's copy
        // holds each landing; a take's wait is on the branch's own queue,
        // whose landings are on the branch.
        if wait.queue == place.base
            && commits.iter().any(|commit| {
                self.history
                    .holds_since(&place.repository, commit, &revision)
            })
        {
            return;
        }
        // A take's conflict is over once the branch holds the revision it
        // was found at. A submission's or a forecast's met the entries, so
        // it is over once the branch holds the landing of each that landed,
        // however far the base has moved since.
        let of_take = matches!(
            wait.cause,
            FixCause::TakeConflicted { .. } | FixCause::TakeFailed { .. }
        );
        let ends_it = match &wait.onto {
            _ if !of_take => commits.as_slice(),
            Some(onto) => std::slice::from_ref(onto),
            None => std::slice::from_ref(&revision),
        };
        let Some(holds) = self.branch_holds(place, queue.as_ref(), ends_it) else {
            return;
        };
        let found = Found::landed(place, &wait, &revision, &landed);
        let limit = self.defaults.send_backs;
        let places = self.fix_place_of(&held);
        let number = self.ask(
            id,
            WaitLanded {
                wait,
                landed,
                commits,
                revision,
                holds,
                of_take,
                found: found.clone(),
                limit,
                places,
            },
        );
        if let Some(Some(number)) = number {
            self.launch_fix(id, number, Some(&found));
        }
    }

    /// The revision of `place`'s base as the host's copy holds it, with no
    /// call to a remote: the merge queue's where it lands the base, else
    /// git's head of the base; none where it cannot be read
    /// (a-host-fetches-only-for-an-act-even-under-load).
    pub(crate) fn base_as_held(&self, place: &PlaceRecord) -> Option<Revision> {
        let queue = self.bound(place).ok().and_then(|bound| bound.merge_queue)?;
        match queue.base_held(&place.repository, &place.base) {
            BaseRevision::At { revision } => Some(revision),
            BaseRevision::Unlanded => self.history.head(&place.repository, &place.base),
            BaseRevision::Refused { .. } => None,
        }
    }

    /// The place standing as the base place `base`'s fix `number`, by the
    /// base place and number it holds, a tidied document aside.
    pub(crate) fn fix_standing(&self, base: &PlaceId, number: u32) -> Option<PlaceId> {
        fix_standing_in(&self.every_held(), base, number)
    }

    /// Whether the base place `base`'s fix `number` is registered and does not
    /// read. So whether it stands is not known, and the base place waits.
    fn fix_unread(&self, base: &PlaceId, number: u32) -> bool {
        let base = self.store.id_of(base);
        let fix = base.map(|base| fix_place(&base, number));
        fix.is_some_and(|fix| self.store.why_unread(&fix).is_some())
    }

    /// Launches the base place `base`'s fix `number`, written live onto
    /// it, inside the settle, as `wake.rs` launches a role's run: of the
    /// identity its launch resolved, on its branch and in its drive, named
    /// as written, at its priority, serving the intent its launch named,
    /// with the words that the base place keeps of it and the goals that
    /// the base place's launch gave,
    /// delivering to its recipients, with its stall bound and nothing else
    /// of its own, its brief what `found` found, or what the base place
    /// holds of its cause where none is given. It names no stream, so the
    /// fix takes its stream by the host's order for its own repository and
    /// kind and its drive, as any launch does. A launch refused because
    /// the fix's place now stands takes that place as the fix. One refused
    /// since the merge queue, its base's head on a remote, or the
    /// repository's default branch could not be read leaves the fix written live,
    /// so the next settle launches it again, and flume's log says once why
    /// it waits. Any other
    /// refusal is held on the fix with its words, counting toward the
    /// bound, and the base place waits on its caller with them.
    pub(crate) fn launch_fix(&self, base: &PlaceId, number: u32, found: Option<&Found>) {
        let Some(read) = self.store.read(base) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        let (Some(fixes_as), Some(fix)) = (
            &place.fixes_as,
            held.fixes.iter().find(|fix| fix.number == number),
        ) else {
            return;
        };
        if fix.ended != FixEnded::Live {
            return;
        }
        let found = found
            .cloned()
            .unwrap_or_else(|| Found::again(&held, &fix.cause));
        let launch = Launch {
            repository: place.repository.clone(),
            kind: fixes_as.identity.spelled.clone(),
            name: fix.name.clone(),
            base: place.branch.clone(),
            brief: Some(found.brief.clone()),
            declaration: (fixes_as.from.source == LAUNCH_SOURCE)
                .then(|| fixes_as.from.declaration_file.clone())
                .flatten(),
            priority: held.priority,
            priority_from: PriorityFrom::Origin,
            recipients: place.recipients.clone(),
            // A base place has no agent, and its fixes work for the same piece.
            rules: place.rules.clone(),
            stall_after: Some(held.stall_after),
            drive: Some(place.drive.clone()),
            intent: match &place.intent {
                IntentKey::Launch { name, .. } => Some(name.clone()),
                IntentKey::Base { .. } => None,
            },
            // The goals of its repository are read at the fix's own base.
            goals: place
                .goals
                .as_ref()
                .filter(|goals| goals.from == TextFrom::Launch)
                .map(|goals| goals.text.clone()),
            intent_brief: place.intent_brief.as_ref().map(|words| words.text.clone()),
            ..Launch::default()
        };
        let fix_of = FixOf {
            place: base.clone(),
            number,
            cause: fix.cause.clone(),
        };
        let Err(unmade) = self.make_place(&launch, None, Some(&fix_of), None, None) else {
            return;
        };
        if self.fix_standing(base, number).is_some() || self.fix_unread(base, number) {
            return;
        }
        if unmade.passes {
            let what = format!("the fix {number} of the base place {base}");
            if self.store.newly_waits(&what) {
                self.log(&format!(
                    "{what} is launched at a later settle: {}",
                    unmade.words
                ));
            }
            return;
        }
        let identity = fixes_as.identity.spelled.clone();
        self.ask(
            base,
            FixRefused {
                number,
                identity,
                reason: unmade.words,
                said: found.said,
            },
        );
    }

    /// A fix written live onto the base place `id` whose place does not
    /// stand, launched now, so a command that died between the two loses
    /// nothing; true where a fix of the base place's is written live,
    /// standing or not, so nothing is forecast or launched beside it.
    pub(crate) fn live_fix(&self, id: &PlaceId, held: &HeldState) -> bool {
        let Some(fix) = held.fixes.iter().find(|fix| fix.ended == FixEnded::Live) else {
            return false;
        };
        if self.fix_standing(id, fix.number).is_some() {
            return true;
        }
        if !self.fix_unread(id, fix.number) {
            self.launch_fix(id, fix.number, None);
            return true;
        }
        // It landed before it stopped reading, or its caller dropped it since,
        // which its drive says.
        let of = self.store.id_of(id);
        let unread = of.map(|of| self.store.facts_of(&fix_place(&of, fix.number)));
        if let Some(unread) = unread.and_then(Result::ok) {
            if let Some(end) = &unread.facts.ended {
                let of = FixOf {
                    place: id.clone(),
                    number: fix.number,
                    cause: fix.cause.clone(),
                };
                let short = unread.short();
                let landed = end.commit.as_ref().filter(|_| end.outcome == "landed");
                let ended = landed.map_or(FixEnded::Dropped, |commit| FixEnded::Landed {
                    commit: Revision::new(commit),
                });
                let how = "was dropped";
                self.ask(
                    id,
                    FixOver {
                        of,
                        short,
                        ended,
                        how,
                    },
                );
            }
        }
        true
    }

    /// Writes onto its base place that the fix `held`, whose making cannot
    /// be finished, was refused for `why`. Its number gives its id in the
    /// store, which that launch has spent, so it is never launched again,
    /// and the base place waits on its caller. True once written or where
    /// nothing is to be written, as for a place that is no fix.
    pub(crate) fn fix_refused(&self, held: &HeldState, why: &str) -> bool {
        let Some(of) = &held.place.fix_of else {
            return true;
        };
        let base = match self.store.read_or_why(&of.place) {
            Ok(Some(read)) => read.state,
            Ok(None) => return true,
            Err(why) => {
                self.log(&format!(
                    "the refusal of {} was not written onto {}: {why}",
                    held.place.id, of.place
                ));
                return false;
            }
        };
        let fixes_as = base.place.fixes_as.as_ref();
        let identity = fixes_as.map_or_else(String::new, |of| of.identity.spelled.clone());
        let refused = FixRefused {
            number: of.number,
            identity,
            reason: why.into(),
            said: Found::again(&base, &of.cause).said,
        };
        self.ask(&of.place, refused).is_some()
    }

    /// Writes how the fix `held` ended onto its base place's fixes, by
    /// compare-and-set, once its work is over: landed with its commit, or
    /// dropped, the base place then waiting on its caller with words
    /// naming the fix and whether it held nothing to submit; a base place
    /// that is gone takes nothing, and one that does not read is waited for.
    /// True once written or nothing is to be written, so the fix is tidied
    /// only after.
    pub(crate) fn fix_ended(&self, held: &HeldState, over: &Over) -> bool {
        let Some(of) = &held.place.fix_of else {
            return true;
        };
        let ended = match over {
            Over::Landed { commit } => FixEnded::Landed {
                commit: commit.clone(),
            },
            Over::Dropped | Over::Done => FixEnded::Dropped,
        };
        let nothing = held
            .ends
            .iter()
            .any(|end| matches!(end.of, EndOf::Nothing { .. }));
        let how = if nothing {
            "ended with nothing to submit"
        } else {
            "was dropped"
        };
        let written = self.ask(
            &of.place,
            FixOver {
                of: of.clone(),
                short: held.place.short(),
                ended,
                how,
            },
        );
        written.is_some() || matches!(self.store.read_or_why(&of.place), Ok(None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spring() -> PlaceRecord {
        let mut place = crate::tests::record(Binding::default());
        place.name = "spring".into();
        place.branch = "train/spring".into();
        place.base = "main".into();
        place
    }

    #[test]
    fn the_bound_counts_the_fixes_against_one_revision() {
        // A kind's bound of 1: one fix launched against c0ffee spends it
        // there, a newer revision starts a new count, and a found with no
        // revision counts every fix
        // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
        let mut held = crate::telemetry::tests::held();
        held.place = spring();
        held.place.kind.fix_limit = Some(1);
        let place_of = |name: &str| PlaceId::new(format!("/r/places/mend--{name}"));
        let at = |head: &str, onto: &str| {
            Found::forecast(
                &spring(),
                &Revision::new(head),
                &Revision::new(onto),
                &["README.md".into()],
                "would conflict: README.md with main",
            )
        };
        assert_eq!(
            decide(&mut held, &at("aaa", "c0ffee"), 2, 10, &place_of),
            Some(1)
        );
        assert_eq!(held.fixes[0].onto, Some(Revision::new("c0ffee")));
        held.fixes[0].ended = FixEnded::Dropped;
        assert_eq!(
            decide(&mut held, &at("bbb", "c0ffee"), 2, 20, &place_of),
            None,
            "the bound spent against c0ffee"
        );
        let waiting = held.submission.waiting.clone().unwrap_or_default();
        assert!(
            waiting.contains("Its kind's 1 fix was launched, as many as it allows"),
            "{waiting}"
        );
        assert_eq!(
            decide(&mut held, &at("bbb", "d00d"), 2, 30, &place_of),
            Some(2),
            "a newer revision starts a new count"
        );
        assert_eq!(held.fixes[1].onto, Some(Revision::new("d00d")));
        assert_eq!(held.fixes[1].name, "spring-2");
        held.fixes[1].ended = FixEnded::Dropped;
        let unread = Found {
            onto: None,
            ..at("ccc", "e5e5")
        };
        held.place.kind.fix_limit = Some(2);
        assert_eq!(
            decide(&mut held, &unread, 2, 40, &place_of),
            None,
            "a found with no revision counts every fix"
        );
        assert_eq!(
            decide(&mut held, &at("ccc", "e5e5"), 2, 50, &place_of),
            Some(3)
        );
    }

    /// The first fixes of two bases whose long names are the same but for
    /// their ends have two names, each one that a place may have.
    #[test]
    fn the_fixes_of_two_long_named_bases_have_two_names() {
        let place_of = |name: &str| PlaceId::new(format!("/r/places/mend--{name}"));
        let names = ["a", "b"].map(|end| {
            let mut held = crate::telemetry::tests::held();
            held.place = spring();
            held.place.name = format!("{}{end}", "s".repeat(185));
            let found = Found::forecast(
                &held.place,
                &Revision::new("aaa"),
                &Revision::new("c0ffee"),
                &["README.md".into()],
                "would conflict: README.md with main",
            );
            assert_eq!(decide(&mut held, &found, 2, 10, &place_of), Some(1));
            held.fixes[0].name.clone()
        });
        assert_ne!(names[0], names[1]);
        for name in names {
            assert_eq!(
                PlaceName::made("fix", &name).map(|made| made.as_str().to_string()),
                Ok(name)
            );
        }
    }

    #[test]
    fn a_fix_after_a_named_entry_landed_names_it_and_its_revision() {
        // base-places' "The brief of a fix after a named entry landed".
        let entry = Contester {
            id: "1205".into(),
            from: "bolt/ahead".into(),
        };
        let words = "conflict on main: README.md with #1205 (bolt/ahead)\n\nThe files contested: README.md.\nThe base's revision the merge queue tested against: c0ffee.\nThe entries it was contested with: #1205 (bolt/ahead).";
        let wait = ContestedHeld {
            cause: FixCause::Conflicted {
                submission: "1206".into(),
            },
            queue: "main".into(),
            with: vec![entry.clone()],
            onto: Some(Revision::new("c0ffee")),
            files: vec!["README.md".into()],
            words: words.into(),
            since: 10,
        };
        let d00d = Revision::new("d00d");
        let found = Found::landed(&spring(), &wait, &d00d, std::slice::from_ref(&entry));
        let (line, after) = found.brief.split_once("\n\n").expect("a line and words");
        assert_eq!(
            line,
            "Take main at d00d into train/spring: its submission conflicted on README.md with #1205 (bolt/ahead), which main holds at d00d. Merge that revision in and commit it, resolving the files contested, before anything else."
        );
        assert_eq!(after, words, "the merge queue's words whole");
        assert_eq!(found.cause, wait.cause);
        assert_eq!(found.onto, Some(d00d.clone()));
        assert!(
            found.said.contains("#1205 (bolt/ahead)") && found.said.contains("d00d"),
            "{}",
            found.said
        );
        for (cause, what) in [
            (
                FixCause::TakeConflicted {
                    submission: "9".into(),
                },
                "its take",
            ),
            (
                FixCause::Forecast {
                    head: Revision::new("aaa111"),
                    onto: Revision::new("c0ffee"),
                },
                "its forecast",
            ),
        ] {
            let line = landed_line(&spring(), &cause, &d00d, &wait.files, &entry.named());
            assert!(
                line.starts_with(&format!(
                    "Take main at d00d into train/spring: {what} conflicted on README.md with #1205 (bolt/ahead), which main holds at d00d."
                )),
                "{line}"
            );
        }
    }

    #[test]
    fn a_forecast_conflicts_fix_takes_the_base_in() {
        let onto = Revision::new("c0ffee");
        let found = Found::forecast(
            &spring(),
            &Revision::new("aaa111"),
            &onto,
            &["README.md".into()],
            "would conflict: README.md with main",
        );
        let mut lines = found.brief.lines();
        assert_eq!(
            lines.next(),
            Some(
                "Take main at c0ffee into train/spring, which the merge queue forecast to conflict with it on README.md: merge that revision in and commit it, resolving the files contested, before anything else."
            )
        );
        assert_eq!(lines.next(), Some(""));
        assert_eq!(
            lines.collect::<Vec<_>>(),
            vec!["would conflict: README.md with main"]
        );
    }

    #[test]
    fn a_conflicting_submissions_fix_takes_the_base_in() {
        let verdict = Verdict::Conflict {
            files: vec!["README.md".into(), "src/lib.rs".into()],
            words: "README.md conflicts with main".into(),
        };
        let found = Found::submission(&spring(), "7", &verdict, Some(&Revision::new("c0ffee")))
            .expect("a conflict's fix");
        assert_eq!(
            found.brief.lines().next(),
            Some(
                "Take main at c0ffee into train/spring, whose submission conflicted with it on README.md and src/lib.rs: merge that revision in and commit it, resolving the files contested, before anything else."
            )
        );
        assert!(found.brief.ends_with("\n\nREADME.md conflicts with main"));
        assert_eq!(
            found.cause,
            FixCause::Conflicted {
                submission: "7".into()
            }
        );
    }

    #[test]
    fn a_failed_submissions_fix_makes_the_checks_pass() {
        let verdict = Verdict::Failed {
            words: "the check test failed".into(),
        };
        let found = Found::submission(&spring(), "8", &verdict, None).expect("a failure's fix");
        assert_eq!(
            found.brief,
            "Make train/spring pass the checks of main that failed on its submission.\n\nthe check test failed"
        );
        assert!(Found::submission(&spring(), "9", &Verdict::Withdrawn, None).is_none());
    }

    #[test]
    fn a_conflicting_takes_fix_takes_the_base_in() {
        // The brief of a conflicting take's fix: its first line asks the
        // fix to merge main at c0ffee into train/spring and commit it,
        // resolving README.md, before anything else, over the merge
        // queue's words whole.
        let verdict = Verdict::Conflict {
            files: vec!["README.md".into()],
            words: "[queue] #4 conflicts on train/spring in README.md.\n\nThe files contested: README.md.\nThe base's revision the merge queue took: c0ffee.".into(),
        };
        let found = Found::take(&spring(), 1, "4", &verdict, Some(&Revision::new("c0ffee")))
            .expect("a conflicting take's fix");
        let mut lines = found.brief.lines();
        assert_eq!(
            lines.next(),
            Some(
                "Merge main at c0ffee into train/spring and commit it, resolving README.md, before anything else: the merge queue's take of main into train/spring conflicted on them."
            )
        );
        assert_eq!(lines.next(), Some(""));
        let words: Vec<&str> = lines.collect();
        assert!(
            words.join("\n").contains("README.md") && words.join("\n").contains("c0ffee"),
            "the merge queue's words: {words:?}"
        );
        assert_eq!(
            found.cause,
            FixCause::TakeConflicted {
                submission: "4".into()
            }
        );
        assert_eq!(cause_words(&found.cause), "a conflicting take");
        assert!(found.said.starts_with("take 1 of main conflicted: "));
    }

    #[test]
    fn a_failed_takes_fix_makes_the_checks_pass() {
        // The brief of a failed take's fix: its first line asks the fix
        // to merge main into train/spring and make it pass the checks that
        // failed when the merge queue took main in, over the merge queue's
        // words naming the check.
        let verdict = Verdict::Failed {
            words: "[queue] #5 failed on train/spring: test.".into(),
        };
        let found = Found::take(&spring(), 2, "5", &verdict, None).expect("a failed take's fix");
        assert_eq!(
            found.brief,
            "Merge main into train/spring and make it pass the checks that failed when the merge queue took main in.\n\n[queue] #5 failed on train/spring: test."
        );
        let at = Found::take(&spring(), 2, "5", &verdict, Some(&Revision::new("d00d")))
            .expect("a failed take's fix");
        assert_eq!(
            at.brief.lines().next(),
            Some(
                "Merge main at d00d into train/spring and make it pass the checks that failed when the merge queue took main in."
            )
        );
        assert_eq!(
            found.cause,
            FixCause::TakeFailed {
                submission: "5".into()
            }
        );
        assert_eq!(cause_words(&found.cause), "a failed take");
        assert_eq!(
            found.said,
            "take 2 of main failed: [queue] #5 failed on train/spring: test."
        );
        assert!(Found::take(&spring(), 2, "6", &Verdict::Withdrawn, None).is_none());
    }
}
