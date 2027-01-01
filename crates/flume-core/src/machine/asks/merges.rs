//! Submissions, takes, forecasts and the fixes of a base place.

use crate::base::{base_place, queue_has, submission_open, waits_after_refusal, waits_unheld};
use crate::fixes::{cause_words, decide, entries_named, found_by, FixPlaces, Found};
use crate::launch::and_list;
use crate::machine::asks::runs::{sent_past_word, stands_at, word_given, word_lapses};
use crate::machine::decide::{family, Decides, Step};
use crate::question_moves::{take_move, MemberMove};
use crate::start::Starts as _;
use crate::submit::{fix_round_of, sent_as, sent_back_by, stages_over, waits_on_its_submission};
use crate::take::{being_asked, read_of, FixWhen, Read, Taken};
use flume_seams::*;

family!(
    Merges: NewerFollowed,
    NothingHeld,
    RequestReadAgain,
    NoAnswer,
    BranchHoldRead,
    UnheldEnded,
    InboxUnread,
    InboxRead,
    EarlierEnded,
    LandingHeld,
    LeftBaseMergeEnded,
    LeftSubmissionEnded,
    BackInQueue,
    ReadAfterRefusal,
    TakenIn,
    SubmissionClaimed,
    MadeBeforeTheEnd,
    StaysOpen,
    SubmitAnswered,
    EntryPastWord,
    PastWordEnded,
    LandedBehind,
    HeadDue,
    VerdictGiven,
    WorkFound,
    WorkOver,
    TakeClaimed,
    TakeAnswered,
    TakeRead,
    CutOffTakeRefused,
    GoneTakeRefused,
    WaitedFix,
    BaseOpened,
    ForecastRead,
    WaitUnlanded,
    WaitLanded,
    FixRefused,
    FixOver,
);

/// The words of a take that flume host's end cut off, of which the merge
/// queue holds no entry.
const CUT_OFF: &str =
    "flume host ended before the merge queue answered the take, and the merge queue holds no entry of it: ask the take again";

/// The words of an open take whose entry the merge queue no longer holds.
pub(crate) const GONE: &str =
    "the merge queue no longer holds the take's entry, so its outcome is not known: ask the take again";

/// The live entry `newest` of the place's branch becomes its submission,
/// while the place waits on the submission `was` alone; the own one's end
/// is told as an earlier submission's by the same write
/// (flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug)]
pub(crate) struct NewerFollowed {
    /// The place's own entry as it was read.
    pub was: Option<String>,
    /// The own entry and the end it came to, where it has one to tell.
    pub end: Option<(String, Verdict)>,
    pub newest: Submission,
}

impl Decides for NewerFollowed {
    /// Whether it was followed now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !waits_on_its_submission(held) || held.submission.id != self.was {
            return Step::Keep(false);
        }
        let ours = &mut held.submission;
        if let Some((id, verdict)) = &self.end {
            ours.earlier.push(EarlierSubmission {
                submit: ours.submits,
                id: id.clone(),
                replaced: false,
                verdict: Some(verdict.clone()),
                sent: ours.sent.clone(),
            });
            ours.submits += 1;
        }
        ours.sent = self.newest.head.clone();
        ours.past_refusal = false;
        ours.id = Some(self.newest.id.clone());
        ours.request = self.newest.request.clone();
        ours.request_read = None;
        ours.waiting = None;
        ours.landing_refused = false;
        Step::Write(true)
    }
}

/// The merge queue holds nothing of the submission that the place waits on
/// alone: the place waits on its caller with `words`, which stand as first
/// written
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
#[derive(Clone, Debug)]
pub(crate) struct NothingHeld {
    pub words: String,
}

impl Decides for NothingHeld {
    /// Whether the wait was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !waits_on_its_submission(held) || held.submission.waiting.is_some() {
            return Step::Keep(false);
        }
        held.submission.waiting = Some(self.words.clone());
        Step::Write(true)
    }
}

/// The place's request, which no intake took in, was read again: the place
/// waits on its caller where the merge queue does not hold it, and that
/// wait ends where it does
/// (a-host-fetches-only-for-an-act-even-under-load).
#[derive(Clone, Debug)]
pub(crate) struct RequestReadAgain {
    pub request: String,
    pub read: RequestRead,
    /// When the read began.
    pub read_at: Seconds,
}

impl Decides for RequestReadAgain {
    /// Whether the read was recorded.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !waits_on_its_submission(held) || held.submission.request.as_ref() != Some(&self.request)
        {
            return Step::Keep(false);
        }
        let ours = &mut held.submission;
        ours.request_read = Some(self.read_at);
        match &self.read {
            RequestRead::Held => ours.waiting = None,
            RequestRead::NotHeld { words } => {
                ours.waiting = Some(format!(
                    "the merge queue does not hold its submission: {words}"
                ));
            }
            RequestRead::CouldNotRead { .. } => {}
        }
        Step::Write(true)
    }
}

/// A hold of the merge queue's on a branch, `of`, keeps the live place's
/// submission or its take waiting: it is an end of the place, recorded once
/// by its key, and moves nothing else
/// (a-key-the-tree-does-not-bear-out-holds-the-branch,
/// flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug)]
pub(crate) struct BranchHoldRead {
    pub of: EndOf,
}

impl Decides for BranchHoldRead {
    /// Whether it was recorded now, where the end stands; none where the
    /// place is not live.
    type Told = Option<bool>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(None);
        }
        if held.ends.iter().any(|end| end.same(&self.of)) {
            return Step::Keep(Some(false));
        }
        held.ends.push(EndHeld {
            of: self.of.clone(),
            read_at: now,
            delivery_recorded: false,
            answer: None,
            claim: None,
        });
        Step::Write(Some(true))
    }
}

/// The entry of a place whose submission the merge queue held nothing of
/// was read live again, which ends the place's wait.
#[derive(Clone, Debug)]
pub(crate) struct UnheldEnded;

impl Decides for UnheldEnded {
    /// Whether the wait was ended now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !waits_unheld(held) {
            return Step::Keep(false);
        }
        held.submission.waiting = None;
        Step::Write(true)
    }
}

/// The place's inbox could not be read, for `reason`, which status names.
#[derive(Clone, Debug)]
pub(crate) struct InboxUnread {
    pub reason: String,
}

impl Decides for InboxUnread {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.submission.unread = Some(self.reason.clone());
        Step::Write(())
    }
}

/// The place's inbox was read past the branches `passed_over`, which
/// status names.
#[derive(Clone, Debug)]
pub(crate) struct InboxRead {
    pub passed_over: Vec<PassedOver>,
}

impl Decides for InboxRead {
    /// Whether that differs from what the read before found.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ours = &mut held.submission;
        let was = ours.unread.take();
        let moved = ours.passed_over != self.passed_over;
        ours.passed_over.clone_from(&self.passed_over);
        Step::Write(was.is_some() || moved)
    }
}

/// How the end of an earlier submission was read.
#[derive(Clone, Debug)]
pub(crate) enum EarlierEnd {
    As(Verdict),
    /// flume's own later submit withdrew it, which is told to nobody.
    Replaced,
    /// The merge queue holds no record of it any more, which is no outcome
    /// and is told to nobody.
    NoRecord,
}

/// The earlier submission `entry` ended as `end` says.
#[derive(Clone, Debug)]
pub(crate) struct EarlierEnded {
    pub entry: String,
    pub end: EarlierEnd,
}

impl Decides for EarlierEnded {
    /// Whether the place held that submission.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let earlier = &mut held.submission.earlier;
        let Some(at) = earlier.iter().position(|one| one.id == self.entry) else {
            return Step::Keep(false);
        };
        match &self.end {
            EarlierEnd::As(verdict) => earlier[at].verdict = Some(verdict.clone()),
            EarlierEnd::Replaced => {
                earlier.remove(at);
            }
            EarlierEnd::NoRecord => {
                let gone = earlier.remove(at);
                held.asks.push(CallerAsk::NoRecord(gone.submit));
            }
        }
        Step::Write(true)
    }
}

/// The forge refused the landing of the submission that the place waits on
/// alone, with `words`: the place waits on its caller with them, as first
/// written
/// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
#[derive(Clone, Debug)]
pub(crate) struct LandingHeld {
    pub words: String,
}

impl Decides for LandingHeld {
    /// Whether the wait was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if held.submission.landing_refused || !waits_on_its_submission(held) {
            return Step::Keep(false);
        }
        held.submission.waiting = Some(format!(
            "the forge refused the submission's landing: {}",
            self.words
        ));
        held.submission.landing_refused = true;
        Step::Write(true)
    }
}

/// The submission whose landing the forge refused is back in the queue,
/// which ends the place's wait on it.
#[derive(Clone, Debug)]
pub(crate) struct BackInQueue;

impl Decides for BackInQueue {
    /// Whether the wait was ended now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !end_held_wait(&mut held.submission) {
            return Step::Keep(false);
        }
        Step::Write(true)
    }
}

/// `entry` of the place's branch becomes its submission, only while the
/// place waits on its caller after a refusal or because the merge queue
/// held nothing of its submission
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
#[derive(Clone, Debug)]
pub(crate) struct ReadAfterRefusal {
    pub entry: Submission,
}

impl Decides for ReadAfterRefusal {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !(waits_after_refusal(held) || waits_unheld(held)) {
            return Step::Keep(false);
        }
        let ours = &mut held.submission;
        ours.sent = self.entry.head.clone();
        ours.past_refusal = false;
        ours.id = Some(self.entry.id.clone());
        ours.request = self.entry.request.clone();
        ours.request_read = None;
        ours.verdict = None;
        ours.waiting = None;
        Step::Write(true)
    }
}

/// An intake took the place's request in as the entry `submission`, which
/// is the place's submission where it holds the commit that flume sent.
#[derive(Clone, Debug)]
pub(crate) struct TakenIn {
    pub submission: Submission,
}

impl Decides for TakenIn {
    /// Whether it was recorded now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ours = &mut held.submission;
        if ours.id.is_some()
            || ours.request.is_none()
            || self.submission.request != ours.request
            || !sent_as(ours, &self.submission)
        {
            return Step::Keep(false);
        }
        ours.past_refusal = false;
        ours.id = Some(self.submission.id.clone());
        Step::Write(true)
    }
}

/// Claims a submit of the live place, due or `retried`, before the merge
/// queue is asked: the place is marked submitting, with no count, the
/// verdict of the submission before cleared and its end told where it is
/// known
/// (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict,
/// flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug)]
pub(crate) struct SubmissionClaimed {
    pub retried: bool,
    /// What stands of the submission before this one.
    pub earlier: Option<EarlierSubmission>,
    /// The place's entry as it was read.
    pub was: Option<String>,
    /// The branch's newest entry before this submit.
    pub before: Option<String>,
}

/// What a submit is asked by, once it is claimed.
#[derive(Debug)]
pub(crate) struct Claimed {
    pub place: PlaceRecord,
    /// The place's submission before the claim.
    pub prior: SubmissionHeld,
    pub priority: i64,
    /// The submission's number in its place, which the write of the merge
    /// queue's answer counts it by. A claim counts nothing, so a submit
    /// that is asked again with no answer recorded has the same one. It is
    /// the next one where the merge queue has it for another commit.
    pub number: u32,
}

impl Decides for SubmissionClaimed {
    /// None where nothing was claimed.
    type Told = Option<Claimed>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live || !(self.retried || held.submission.due) {
            return Step::Keep(None);
        }
        // In the one write from which the work is in the merge queue, so an
        // amendment is kept before it, and is checked here, or after it, and
        // is answered as queued
        // (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
        if crate::amendments::holds_the_end(held) {
            return Step::Keep(None);
        }
        // A stage started again since the submit was asked for comes first.
        if crate::sending::may_send(held).is_err() {
            return Step::Keep(None);
        }
        if let Some(chart) = &mut held.chart {
            chart.again = None;
        }
        let prior = held.submission.clone();
        // The submission before, where no settle wrote its verdict
        // meanwhile: its end told by this write where it is known.
        if let Some(earlier) = &self.earlier {
            if submission_open(held)
                && held.submission.id == self.was
                && !prior.earlier.iter().any(|one| one.id == earlier.id)
            {
                held.submission.earlier.push(earlier.clone());
            }
        }
        held.submission.due = false;
        held.submission.cut_off = false;
        held.submission.submitting = true;
        if let Some(previous) = held.submission.id.take() {
            held.submission.before = Some(previous);
        }
        if self.before.is_some() {
            held.submission.before.clone_from(&self.before);
        }
        held.submission.request = None;
        held.submission.request_read = None;
        held.submission.verdict = None;
        held.submission.onto = None;
        held.submission.waiting = None;
        held.submission.landing_refused = false;
        held.submission.sent = None;
        held.submission.past_refusal = false;
        // A caller's retry while a base place waits on the entries its
        // conflict named ends the wait: the new submission's outcome
        // decides anew
        // (a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry).
        held.contested = None;
        Step::Write(Some(Claimed {
            place: held.place.clone(),
            number: prior.submits + 1,
            prior,
            priority: held.priority,
        }))
    }
}

/// The entry `made`, which the merge queue made of a submit that flume
/// host's end cut off, is the place's submission, counted once
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[derive(Clone, Debug)]
pub(crate) struct MadeBeforeTheEnd {
    pub made: Submission,
}

impl Decides for MadeBeforeTheEnd {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if held.phase != Phase::Live || !count_made(&mut held.submission, &self.made) {
            return Step::Keep(false);
        }
        Step::Write(true)
    }
}

/// Counts the entry `made` of a submit that flume host's end cut off as the
/// place's submission: false where no submit was cut off.
fn count_made(ours: &mut SubmissionHeld, made: &Submission) -> bool {
    if !ours.cut_off {
        return false;
    }
    ours.cut_off = false;
    ours.unanswered = None;
    ours.due = false;
    ours.submits += 1;
    ours.sent = made.head.clone();
    ours.past_refusal = false;
    ours.id = Some(made.id.clone());
    ours.request = made.request.clone();
    replaced_by(ours, Some(&made.id));
    true
}

/// Gives the place's open submission its verdict where the place's work is
/// over as landed as `commit`, so that no submission of an ended place reads
/// as one still in the queue. One that is not counted is none yet.
fn landing_ends(ours: &mut SubmissionHeld, commit: &Revision) {
    let counted = ours.submits > 0 && !ours.submitting && !ours.cut_off;
    if counted && ours.verdict.is_none() {
        ours.verdict = Some(Verdict::Landed {
            commit: commit.clone(),
            place_removed: false,
            branch_removed: false,
        });
        ours.waiting = None;
        ours.waiting_since = None;
    }
}

/// A submit is counted, and the place's submission stays `open`, the entry
/// that the base's records hold open for its branch.
#[derive(Clone, Debug)]
pub(crate) struct StaysOpen {
    pub open: Submission,
    /// The number that the submit was asked by.
    pub number: u32,
    /// The place's submission before the submit was claimed.
    pub prior: SubmissionHeld,
}

impl Decides for StaysOpen {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let (open, prior) = (&self.open, &self.prior);
        let ours = &mut held.submission;
        ours.submitting = false;
        ours.unanswered = None;
        ours.submits = self.number;
        ours.sent = open.head.clone();
        ours.id = Some(open.id.clone());
        ours.request = open.request.clone().or_else(|| prior.request.clone());
        ours.before = prior.before.clone();
        ours.earlier.retain(|one| one.id != open.id);
        Step::Write(())
    }
}

/// The merge queue answered a submit, which is counted: with the entry it
/// made, with the request it opened, or with its refusal, after which the
/// place waits on its caller
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
#[derive(Clone, Debug)]
pub(crate) struct SubmitAnswered {
    pub submission: Option<Submission>,
    /// The number that the merge queue took it under.
    pub number: u32,
    pub request: Option<String>,
    /// The commit that flume asked the merge queue to take.
    pub sent: Option<Revision>,
    /// The place's submission before the submit was claimed.
    pub prior: SubmissionHeld,
    /// The branch's newest entry before the submit.
    pub before: Option<String>,
    /// Why the merge queue refused it.
    pub refused: Option<String>,
}

impl Decides for SubmitAnswered {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let submission = self.submission.as_ref();
        held.submission.submitting = false;
        held.submission.unanswered = None;
        held.submission.request_read = self.request.as_ref().map(|_| now);
        held.submission.submits = self.number;
        match &self.refused {
            Some(reason) => refuse(&mut held.submission, reason),
            None => replaced_by(
                &mut held.submission,
                submission.map(|submission| submission.id.as_str()),
            ),
        }
        held.submission.sent = submission
            .and_then(|submission| submission.head.clone())
            .or_else(|| self.sent.clone())
            .filter(|_| self.refused.is_none());
        held.submission.id = submission.map(|submission| submission.id.clone());
        held.submission.request = submission
            .and_then(|submission| submission.request.clone())
            .or_else(|| self.request.clone());
        if self.before.is_some() {
            held.submission.before.clone_from(&self.before);
        }
        if held.submission.id.is_some() && held.submission.before == held.submission.id {
            held.submission.before = self
                .prior
                .before
                .clone()
                .filter(|earlier| held.submission.id.as_ref() != Some(earlier));
        }
        // The branch landed while the merge queue was asked.
        if let Phase::Over {
            over: Over::Landed { commit },
            ..
        } = &held.phase
        {
            landing_ends(&mut held.submission, commit);
        }
        Step::Write(())
    }
}

/// The merge queue has `entry` of the place's branch at a commit that its
/// caller's word does not hold for. It is counted, so that its withdrawal is
/// asked until its end is known, and it moves the place nowhere: nothing is due,
/// and the place waits for that word again where its branch left the commit that
/// the word was given at
/// (a-stages-end-takes-the-policy-auto-or-manual).
#[derive(Clone, Debug)]
pub(crate) struct EntryPastWord {
    pub entry: Submission,
    /// Where the place's branch stands; none where that could not be read.
    pub head: Option<Revision>,
    /// The number that a submit which is being made was asked by.
    pub asked: Option<u32>,
}

impl Decides for EntryPastWord {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let id = &self.entry.id;
        let Some(made) = self
            .entry
            .head
            .as_ref()
            .filter(|_| held.phase == Phase::Live)
        else {
            return Step::Keep(false);
        };
        let word = word_given(held)
            .zip(self.head.as_ref())
            .filter(|((_, given), head)| given != head)
            .map(|((index, _), head)| (index, head));
        let ours = &mut held.submission;
        if ours.id.as_ref() == Some(id) && word.is_none() {
            return Step::Keep(false);
        }
        if ours.id.as_ref() != Some(id) {
            let open = ours.submits > 0 && ours.verdict.is_none();
            // A refused submit was counted, and may have made this entry.
            let refused = matches!(ours.verdict, Some(Verdict::Refused { .. }))
                && ours.id.is_none()
                && !ours.cut_off;
            let number = ours.submits + u32::from(!refused);
            if let Some(was) = ours.id.take() {
                if open {
                    ours.earlier.push(EarlierSubmission {
                        submit: ours.submits,
                        id: was.clone(),
                        replaced: false,
                        verdict: None,
                        sent: ours.sent.clone(),
                    });
                }
                ours.before = Some(was);
            }
            ours.submits = self.asked.unwrap_or(number);
            ours.id = Some(id.clone());
            replaced_by(ours, Some(id));
        }
        ours.request = self.entry.request.clone();
        ours.request_read = None;
        ours.sent = Some(made.clone());
        ours.verdict = None;
        ours.onto = None;
        ours.submitting = false;
        ours.cut_off = false;
        ours.unanswered = None;
        ours.due = false;
        ours.waiting = None;
        ours.landing_refused = false;
        ours.past_refusal = false;
        if let Some((index, head)) = word {
            word_lapses(held, index, head, now);
            stands_at(held, index, Some(head), now);
        }
        Step::Write(true)
    }
}

/// The place's submission `number`, of a commit that came after its caller's
/// word, ended as `verdict` says. It starts nothing and ends nothing: the place
/// waits for that word as before.
#[derive(Clone, Debug)]
pub(crate) struct PastWordEnded {
    pub number: u32,
    pub verdict: Verdict,
}

impl Decides for PastWordEnded {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ours = &held.submission;
        if sent_past_word(held).is_none() || ours.verdict.is_some() || ours.submits != self.number {
            return Step::Keep(false);
        }
        held.submission.verdict = Some(self.verdict.clone());
        // The next agent of the fix round gets the words of a failure.
        if let Verdict::Failed { words } | Verdict::Conflict { words, .. } = &self.verdict {
            if held.chart.is_some() {
                let failed = crate::chart::failure_words(&held.submission);
                held.chart
                    .iter_mut()
                    .for_each(|chart| chart.words = failed.clone());
            } else if let Some(target) = fix_round_of(held) {
                keeps_words(held, target, words);
            }
        }
        Step::Write(true)
    }
}

/// The submit that is being asked got no answer, `words` what was said of
/// it: it is not counted, and its submission is due again under the same
/// number, as one that a stop cut off is
/// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
#[derive(Clone, Debug)]
pub(crate) struct NoAnswer {
    pub words: String,
}

impl Decides for NoAnswer {
    /// Whether it was recorded now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let ours = &mut held.submission;
        if !ours.submitting {
            return Step::Keep(false);
        }
        ours.submitting = false;
        ours.cut_off = true;
        ours.due = true;
        let times = ours.unanswered.as_ref().map_or(0, |earlier| earlier.times);
        ours.unanswered = Some(SubmitUnanswered {
            times: times + 1,
            at: now,
            words: self.words.clone(),
        });
        Step::Write(true)
    }
}

/// The place's submission `was` landed as `commit` while its work goes on: the
/// branch holds a change that did not land with it, or a stage runs again. Its
/// end is told, and the head is due where the stages are over; else the end of
/// the last one makes it so. A base place is submitted at its caller's ask
/// alone
/// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
#[derive(Clone, Debug)]
pub(crate) struct LandedBehind {
    pub was: Option<String>,
    pub commit: Revision,
}

impl Decides for LandedBehind {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ours = &held.submission;
        if held.phase != Phase::Live
            || !submission_open(held)
            || ours.submitting
            || ours.cut_off
            || ours.id != self.was
        {
            return Step::Keep(false);
        }
        let due = ours.due || (stages_over(held) && !base_place(&held.place.kind));
        let ours = &mut held.submission;
        ours.verdict = Some(Verdict::Landed {
            commit: self.commit.clone(),
            place_removed: false,
            branch_removed: false,
        });
        ours.waiting = None;
        ours.landing_refused = false;
        ours.unanswered = None;
        ours.due = due;
        Step::Write(true)
    }
}

/// The merge queue has an entry of the place's branch that does not hold the
/// head: the head is due, where the stages are over, nothing else is, and no
/// failure or withdrawal waits on the place's caller.
#[derive(Clone, Debug)]
pub(crate) struct HeadDue;

impl Decides for HeadDue {
    /// Whether it was made due now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ours = &held.submission;
        if ours.due
            || ours.submitting
            || ours.cut_off
            || base_place(&held.place.kind)
            || !stages_over(held)
            || !matches!(
                ours.verdict,
                None | Some(Verdict::Refused { .. } | Verdict::Landed { .. })
            )
        {
            return Step::Keep(false);
        }
        let ours = &mut held.submission;
        ours.due = true;
        ours.waiting = None;
        ours.landing_refused = false;
        ours.unanswered = None;
        Step::Write(true)
    }
}

/// The place's submission came to `verdict`, a conflict's at `onto` where
/// it is known. A failure or a conflict is acted on once: it starts the
/// kind's fix round, launches a base place's fix, or has a base place wait
/// on the entries `with` that its conflict named
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound,
/// a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
/// every-act-of-flume-is-safe-to-repeat).
#[derive(Clone, Debug)]
pub(crate) struct VerdictGiven {
    pub verdict: Verdict,
    /// The base's revision that a conflict was tested against, or that the
    /// host's copy held as a base place's failure was read.
    pub onto: Option<Revision>,
    pub with: Vec<Contester>,
    /// flume's bound on going back, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
    /// The head of the branch that flume keeps of a place whose work landed.
    pub kept: Option<Revision>,
}

/// What follows a verdict's write: the place's fix round started at a
/// stage, a base place's fix launched by its number for
/// what found it, or a base place's wait on the entries its conflict
/// named read.
#[derive(Clone, Debug)]
pub(crate) enum After {
    Back(usize),
    Fix(u32, Found),
    Contested,
}

impl Decides for VerdictGiven {
    /// What the asker does after, where anything.
    type Told = Option<After>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let (verdict, onto) = (&self.verdict, &self.onto);
        if matches!(verdict, Verdict::Failed { .. } | Verdict::Conflict { .. })
            && held.submission.verdict.is_some()
        {
            return Step::Keep(None);
        }
        // A verdict on a held landing ends its wait, each arm below
        // writing the place's next.
        end_held_wait(&mut held.submission);
        held.submission.verdict = Some(verdict.clone());
        held.submission.onto = onto
            .clone()
            .filter(|_| matches!(verdict, Verdict::Conflict { .. }));
        held.asks.push(CallerAsk::Entries(self.with.clone()));
        let (cause, words) = match verdict {
            Verdict::Landed { commit, .. } => {
                // The landing's end is committed before the write that
                // makes the place over; where the store refuses it, the
                // place stays live and nothing is confirmed, so the
                // merge queue gives the outcome again
                // (flume-confirms-an-outcome-only-once-it-acted-on-it).
                if held.phase == Phase::Live {
                    held.asks
                        .extend(self.kept.clone().map(CallerAsk::BranchKept));
                    held.phase = Phase::Over {
                        over: Over::Landed {
                            commit: commit.clone(),
                        },
                        kept: None,
                    };
                }
                held.submission.due = false;
                return Step::Write(None);
            }
            Verdict::Withdrawn => {
                held.submission.waiting = Some("the merge queue withdrew the submission".into());
                return Step::Write(None);
            }
            Verdict::Refused { reason } => {
                refuse(&mut held.submission, reason);
                return Step::Write(None);
            }
            Verdict::Failed { words } => ("the submission failed", words),
            Verdict::Conflict { words, .. } => ("the submission conflicted with its base", words),
        };
        if held.phase != Phase::Live {
            return Step::Write(None);
        }
        // A statechart place's outcome is evidence its statechart
        // reads at the next tick: no fix round starts, and its words
        // wait for the stage the run enters next
        // (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
        if let Some(chart) = held.chart.as_mut() {
            chart.words = crate::chart::failure_words(&held.submission);
            return Step::Write(None);
        }
        if base_place(&held.place.kind) {
            let submission = held.submission.id.clone().unwrap_or_default();
            if let (Verdict::Conflict { files, words }, false) = (verdict, self.with.is_empty()) {
                held.contested = Some(ContestedHeld {
                    cause: FixCause::Conflicted { submission },
                    queue: held.place.base.clone(),
                    with: self.with.clone(),
                    onto: onto.clone(),
                    files: files.clone(),
                    words: words.clone(),
                    since: now,
                });
                held.submission.waiting = None;
                return Step::Write(Some(After::Contested));
            }
            let found = Found::submission(&held.place, &submission, verdict, onto.as_ref());
            if let (Some(_), Some(found)) = (&held.place.fixes_as, found) {
                held.submission.waiting = Some(found.said.clone());
                let fix = decide(held, &found, self.limit, now, &|name| self.places.of(name));
                return Step::Write(fix.map(|number| After::Fix(number, found)));
            }
            held.submission.waiting = Some(format!("{cause}: {words}"));
            return Step::Write(None);
        }
        Step::Write(fix_round(held, self.limit, cause, words).map(After::Back))
    }
}

/// The kind's last stage, at `index`, ended short having found work, its
/// agent ended: the kind's fix round starts with the findings as its words
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
#[derive(Clone, Debug)]
pub(crate) struct WorkFound {
    /// The stage that was asked for, else the current one is meant.
    pub at: Option<usize>,
    pub index: usize,
    /// flume's bound on going back, for a kind that gives none.
    pub limit: u32,
}

impl Decides for WorkFound {
    /// The stage to start, none past the bound; and none of it where the
    /// place moved on.
    type Told = Option<Option<usize>>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        let index = self.index;
        if held.live_start().is_some() || self.at.or(held.current) != Some(index) {
            return Step::Keep(None);
        }
        if !sent_back_by(held, index) {
            return Step::Keep(None);
        }
        let words = held.stages[index]
            .end
            .as_ref()
            .and_then(|end| end.words.clone())
            .unwrap_or_default();
        let cause = format!("the {} stage found work", held.stages[index].name);
        Step::Write(Some(fix_round(held, self.limit, &cause, &words)))
    }
}

/// The live place's work is over as `over`, in the one write where `with`
/// holds, the end of the work carrying `words` where given, and `head`, that
/// of the branch that flume keeps
/// (an-act-is-done-only-after-its-event-is-committed,
/// every-act-of-flume-is-safe-to-repeat).
#[derive(Clone, Debug)]
pub(crate) struct WorkOver {
    pub over: Over,
    pub words: Option<String>,
    pub head: Option<Revision>,
    pub with: OverWith,
}

/// What the write that makes a place's work over changes with it.
#[derive(Clone, Debug)]
pub(crate) enum OverWith {
    Nothing,
    /// The end that stands in place of a done's, of a place that holds no
    /// change against its base at `head`: only while no agent of it runs
    /// and its submission is due or `retried`.
    NothingLeft {
        retried: bool,
        words: String,
        head: Revision,
    },
    /// The count of a submit that the merge queue refused, the branch
    /// landed already.
    /// The submit is counted, by the number that it was asked by.
    SubmitCounted(u32),
    /// The entry of a submit that flume host's end cut off, read landed: it
    /// is counted as the place's submission, where one was cut off.
    EntryMade(Submission),
    /// The person's round that the stage at `index` waits on, its newest
    /// act in `entry`, only where it is not taken yet
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    RoundTaken {
        index: usize,
        entry: u64,
    },
    /// The member's move that the act runs, where it runs one.
    MoveTaken(Option<MemberMove>),
}

impl OverWith {
    /// Changes `held` at `now`: false where it does not hold, and the
    /// place's work goes on.
    fn holds(&self, held: &mut HeldState, now: Seconds) -> bool {
        match self {
            OverWith::Nothing => true,
            OverWith::NothingLeft {
                retried,
                words,
                head,
            } => {
                if !(*retried || held.submission.due)
                    || held.live_start().is_some()
                    || crate::amendments::holds_the_end(held)
                {
                    return false;
                }
                held.submission.cut_off = false;
                held.submission.unanswered = None;
                held.ends.push(EndHeld {
                    of: EndOf::Nothing {
                        words: words.clone(),
                        head: Some(head.clone()),
                    },
                    read_at: now,
                    delivery_recorded: false,
                    answer: None,
                    claim: None,
                });
                true
            }
            OverWith::SubmitCounted(number) => {
                held.submission.submitting = false;
                held.submission.unanswered = None;
                held.submission.submits = *number;
                true
            }
            OverWith::EntryMade(made) => {
                count_made(&mut held.submission, made);
                true
            }
            OverWith::RoundTaken { index, entry } => crate::round::take(held, *index, *entry, now),
            OverWith::MoveTaken(made) => {
                take_move(held, made.as_ref());
                true
            }
        }
    }
}

impl Decides for WorkOver {
    /// Whether the place's work is over by this ask, or was already where
    /// no words are given.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        if !matches!(held.phase, Phase::Live) {
            return Step::Keep(self.words.is_none());
        }
        if !self.with.holds(held, now) {
            return Step::Keep(false);
        }
        held.asks
            .extend(self.head.clone().map(CallerAsk::BranchKept));
        held.phase = Phase::Over {
            over: self.over.clone(),
            kept: None,
        };
        held.submission.due = false;
        end_held_wait(&mut held.submission);
        if let Over::Landed { commit } = &self.over {
            landing_ends(&mut held.submission, commit);
        }
        if let Some(words) = &self.words {
            held.ends.push(EndHeld {
                of: EndOf::Over {
                    over: self.over.clone(),
                    words: Some(words.clone()),
                    head: self.head.clone(),
                },
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
        Step::Write(true)
    }
}

/// Claims a take of the base into the base place's branch, before the
/// merge queue is asked
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
#[derive(Clone, Debug)]
pub(crate) struct TakeClaimed {
    /// The place's take as the newest take of its branch was read.
    pub was: Option<String>,
    /// That newest take, which is never the claimed take's own entry.
    pub before: Option<String>,
}

/// What the claim of a take found.
#[derive(Clone, Debug)]
pub(crate) enum TakeClaim {
    /// The take is claimed, its merge queue to be called with the place's
    /// priority as the claim read it.
    Claimed(i64),
    /// Another take was made since the newest was read.
    Moved,
    /// A take is open, which the ask answers.
    Open,
    /// The ask is refused, with why.
    Refused(String),
}

impl Decides for TakeClaimed {
    type Told = TakeClaim;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<TakeClaim> {
        if held.phase == Phase::Live && held.take.open() {
            return Step::Keep(TakeClaim::Open);
        }
        if let Some(why) = no_take(held) {
            return Step::Keep(TakeClaim::Refused(why));
        }
        let take = &mut held.take;
        if take.id != self.was {
            return Step::Keep(TakeClaim::Moved);
        }
        take.asking = true;
        take.cut_off = false;
        if let Some(previous) = take.id.take() {
            take.before = Some(previous);
        }
        if self.before.is_some() {
            take.before.clone_from(&self.before);
        }
        take.request = None;
        take.verdict = None;
        take.held = None;
        take.fix_waits = false;
        take.head = None;
        Step::Write(TakeClaim::Claimed(held.priority))
    }
}

/// The merge queue answered the take that was claimed: it is counted, and
/// what it came to at once is acted on
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
#[derive(Clone, Debug)]
pub(crate) struct TakeAnswered {
    /// The base's revision that it takes, where it could be read.
    pub revision: Option<Revision>,
    /// When the merge queue was asked.
    pub asked: Seconds,
    pub id: Option<String>,
    pub request: Option<String>,
    /// The newest take before this one.
    pub before: Option<String>,
    pub outcome: Option<Taken>,
    /// The branch's head as it ended, where it did and that was read.
    pub head: Option<Revision>,
    /// When the fix of that outcome launches.
    pub when: FixWhen,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for TakeAnswered {
    /// The fix to launch, by its number, with what found it.
    type Told = Option<(u32, Found)>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        let take = &mut held.take;
        if !take.asking {
            return Step::Keep(None);
        }
        take.asking = false;
        take.cut_off = false;
        take.takes += 1;
        take.revision.clone_from(&self.revision);
        take.asked = Some(self.asked);
        take.id.clone_from(&self.id);
        take.request.clone_from(&self.request);
        if self.before.is_some() {
            take.before.clone_from(&self.before);
        }
        held.take.head.clone_from(&self.head);
        let fix = match self.outcome.clone() {
            Some(outcome) => hold_outcome(
                held,
                outcome,
                self.limit,
                self.asked,
                &self.places,
                &self.when,
            ),
            None => None,
        };
        Step::Write(fix)
    }
}

/// A settle read `submission`, a take of the base into the base place's
/// branch: a new one is counted, and what it came to is acted on once
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask,
/// flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug)]
pub(crate) struct TakeRead {
    pub submission: Submission,
    /// What it came to; none while it is open.
    pub taken: Option<Taken>,
    /// The branch's head as it ended, where it did and that was read.
    pub head: Option<Revision>,
    /// When the fix of that outcome launches.
    pub when: FixWhen,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for TakeRead {
    /// The fix to launch, by its number, with what found it.
    type Told = Option<(u32, Found)>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let submission = &self.submission;
        if held.phase != Phase::Live || being_asked(&held.take) {
            return Step::Keep(None);
        }
        let read = read_of(&held.take, submission);
        let take = &mut held.take;
        match read {
            Read::Nothing => return Step::Keep(None),
            Read::New => {
                take.takes += 1;
                take.asked = Some(now);
                take.request = submission.request.clone();
                take.revision = taken_at(&submission.state);
                take.verdict = None;
                take.held = None;
                take.fix_waits = false;
                take.head = None;
            }
            // A take whose asking command ended before it recorded the
            // merge queue's answer is counted once its entry is read.
            Read::Ours if take.asking => {
                take.asking = false;
                take.cut_off = false;
                take.takes += 1;
                take.asked = take.asked.or(Some(now));
            }
            Read::Ours => {}
        }
        take.id = Some(submission.id.clone());
        let Some(taken) = self.taken.clone() else {
            return Step::Write(None);
        };
        held.take.head.clone_from(&self.head);
        Step::Write(hold_outcome(
            held,
            taken,
            self.limit,
            now,
            &self.places,
            &self.when,
        ))
    }
}

/// The merge queue holds no entry of the take that flume host's end cut
/// off: it is counted and held refused, and launches nothing
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
#[derive(Clone, Debug)]
pub(crate) struct CutOffTakeRefused {
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for CutOffTakeRefused {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let take = &mut held.take;
        if held.phase != Phase::Live || !(take.cut_off && take.asking) {
            return Step::Keep(());
        }
        take.asking = false;
        take.cut_off = false;
        take.takes += 1;
        take.asked = Some(now);
        let refused = Taken::Refused(CUT_OFF.into());
        hold_outcome(held, refused, self.limit, now, &self.places, &FixWhen::Now);
        Step::Write(())
    }
}

/// The merge queue no longer holds the entry `own` of the open take: it is
/// held refused, and launches nothing
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
#[derive(Clone, Debug)]
pub(crate) struct GoneTakeRefused {
    pub own: String,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for GoneTakeRefused {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let take = &mut held.take;
        let ours = take.id.as_ref() == Some(&self.own);
        if held.phase != Phase::Live || being_asked(take) || !(take.open() && ours) {
            return Step::Keep(());
        }
        let refused = Taken::Refused(GONE.into());
        hold_outcome(held, refused, self.limit, now, &self.places, &FixWhen::Now);
        Step::Write(())
    }
}

/// The open take `was` of a base place that landed came to `verdict`. The
/// place's work is over, so it launches no fix.
#[derive(Clone, Debug)]
pub(crate) struct LeftBaseMergeEnded {
    /// The take as the tidy read it.
    pub was: TakeHeld,
    pub verdict: Verdict,
}

impl Decides for LeftBaseMergeEnded {
    /// Whether it was written now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let take = &mut held.take;
        // The command that asks a take alone records its answer.
        if being_asked(take) || !take.open() || *take != self.was {
            return Step::Keep(false);
        }
        if take.asking {
            take.asking = false;
            take.cut_off = false;
            take.takes += 1;
            take.asked = Some(now);
            take.revision = None;
        }
        take.held = None;
        take.fix_waits = false;
        take.verdict = Some(self.verdict.clone());
        Step::Write(true)
    }
}

/// The submission `number` of the place that was dropped left the merge queue
/// as `verdict` says. It starts nothing, and the place waits on nothing.
#[derive(Clone, Debug)]
pub(crate) struct LeftSubmissionEnded {
    pub number: u32,
    pub verdict: Verdict,
}

impl Decides for LeftSubmissionEnded {
    /// Whether the place's state holds an end of it.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let over = matches!(held.phase, Phase::Over { .. });
        let ours = &mut held.submission;
        if !over || ours.submitting || ours.submits != self.number {
            return Step::Keep(false);
        }
        if ours.verdict.is_some() {
            return Step::Keep(true);
        }
        ours.verdict = Some(self.verdict.clone());
        ours.waiting = None;
        ours.waiting_since = None;
        ours.landing_refused = false;
        ours.cut_off = false;
        ours.unanswered = None;
        Step::Write(true)
    }
}

/// No place stands on the branch any more, so the wait of the fix of the
/// take `was` ends: the fix is launched, or none where what the take met is
/// `over`
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
#[derive(Clone, Debug)]
pub(crate) struct WaitedFix {
    /// The take as this settle read it.
    pub was: TakeHeld,
    pub over: bool,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for WaitedFix {
    /// The fix to launch, by its number, with what found it.
    type Told = Option<(u32, Found)>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live || held.take != self.was {
            return Step::Keep(None);
        }
        held.take.fix_waits = false;
        let submission = held.take.id.clone().unwrap_or_default();
        let cause = match &held.take.verdict {
            Some(Verdict::Failed { .. }) => FixCause::TakeFailed { submission },
            Some(Verdict::Conflict { .. }) => FixCause::TakeConflicted { submission },
            _ => return Step::Write(None),
        };
        let found = Found::again(held, &cause);
        if self.over {
            if let FixCause::TakeFailed { .. } = cause {
                held.submission.waiting = Some(format!(
                    "{}. {} has moved since, so no fix was launched: ask the take again",
                    found.said, held.place.branch
                ));
            }
            return Step::Write(None);
        }
        let fix = decide(held, &found, self.limit, now, &|name| self.places.of(name));
        Step::Write(fix.map(|number| (number, found)))
    }
}

/// The merge queue opened the base place's branch at `revision`: the place
/// is live (a-launch-makes-one-place-whole-or-leaves-nothing).
#[derive(Clone, Debug)]
pub(crate) struct BaseOpened {
    pub revision: Revision,
}

impl Decides for BaseOpened {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.place.base_revision = self.revision.clone();
        held.phase = Phase::Live;
        Step::Write(())
    }
}

/// The merge queue's forecast of the base place's branch was read: it is
/// held where it says another thing than the one held, one that could not
/// be read never, and what it found launches a fix or has the place wait
/// on the entries it names
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
#[derive(Clone, Debug)]
pub(crate) struct ForecastRead {
    pub forecast: Forecast,
    pub read_at: Seconds,
    /// The conflict with the base itself, where it forecast one.
    pub found: Option<Found>,
    /// The wait on the entries queued ahead, where it names some.
    pub contested: Option<ContestedHeld>,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for ForecastRead {
    /// The number of the fix to launch.
    type Told = Option<u32>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(None);
        }
        if !held
            .forecast
            .as_ref()
            .is_some_and(|was| same_forecast(&was.forecast, &self.forecast))
        {
            held.forecast = Some(ForecastHeld {
                at: self.read_at,
                forecast: self.forecast.clone(),
            });
        }
        if held.contested.is_none() && self.contested.is_some() {
            held.contested.clone_from(&self.contested);
        }
        let number = self
            .found
            .as_ref()
            .and_then(|found| decide(held, found, self.limit, now, &|name| self.places.of(name)));
        Step::Write(number)
    }
}

/// Each entry that the base place's conflict named left the merge queue
/// unlanded: the wait on them ends, and the place waits on its caller with
/// `words`, where given
/// (a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry).
#[derive(Clone, Debug)]
pub(crate) struct WaitUnlanded {
    /// The wait as it was read.
    pub wait: ContestedHeld,
    pub words: Option<String>,
}

impl Decides for WaitUnlanded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if held.phase != Phase::Live || held.contested.as_ref() != Some(&self.wait) {
            return Step::Keep(());
        }
        held.contested = None;
        if let Some(words) = &self.words {
            held.submission.waiting = Some(words.clone());
        }
        Step::Write(())
    }
}

/// Some of the entries that the base place's conflict named landed: the
/// wait on them ends, and a fix takes the base in, or none where the branch
/// holds what the conflict met already
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
/// a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry).
#[derive(Clone, Debug)]
pub(crate) struct WaitLanded {
    /// The wait as it was read.
    pub wait: ContestedHeld,
    /// The entries that landed, and the commit of each.
    pub landed: Vec<Contester>,
    pub commits: Vec<Revision>,
    /// The base's revision as the host's copy holds it.
    pub revision: Revision,
    /// Whether the branch holds what the conflict met.
    pub holds: bool,
    /// Whether a take conflicted.
    pub of_take: bool,
    pub found: Found,
    /// flume's bound on fixes, for a kind that gives none.
    pub limit: u32,
    pub places: FixPlaces,
}

impl Decides for WaitLanded {
    /// The number of the fix to launch.
    type Told = Option<u32>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let wait = &self.wait;
        if held.phase != Phase::Live || held.contested.as_ref() != Some(wait) {
            return Step::Keep(None);
        }
        held.contested = None;
        let what = found_by(&wait.cause);
        if self.holds && self.of_take {
            held.submission.waiting = Some(format!(
                "{what} conflicted with {}, and {} holds {} at {} already, so it waits on its caller's retry: {}",
                entries_named(&self.landed),
                held.place.branch,
                held.place.base,
                wait.onto.as_ref().unwrap_or(&self.revision),
                wait.words
            ));
            return Step::Write(None);
        }
        if self.holds {
            held.submission.waiting = Some(format!(
                "{what} conflicted with {}, and {} holds {} already, so it waits on its caller's retry: {}",
                entries_named(&self.landed),
                held.place.branch,
                landings_named(&self.landed, &self.commits),
                wait.words
            ));
            return Step::Write(None);
        }
        held.submission.waiting = Some(self.found.said.clone());
        if held.place.fixes_as.is_none() {
            return Step::Write(None);
        }
        Step::Write(decide(held, &self.found, self.limit, now, &|name| {
            self.places.of(name)
        }))
    }
}

/// The launch of the base place's fix `number`, of the kind `identity`,
/// was refused for `reason`: the fix ends so, and the place waits on its
/// caller with that and with what was `said` of what the fix is for.
#[derive(Clone, Debug)]
pub(crate) struct FixRefused {
    pub number: u32,
    pub identity: String,
    pub reason: String,
    pub said: String,
}

impl Decides for FixRefused {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let (number, identity, reason) = (self.number, &self.identity, &self.reason);
        let Some(fix) = held.fixes.iter_mut().find(|fix| fix.number == number) else {
            return Step::Keep(());
        };
        if fix.ended != FixEnded::Live {
            return Step::Keep(());
        }
        fix.ended = FixEnded::Refused {
            reason: reason.clone(),
        };
        held.submission.waiting = Some(format!(
            "The fix {number}, {identity}, was not launched: {reason}. {}",
            self.said
        ));
        Step::Write(())
    }
}

/// The work of the base place's fix `of`, the place `short`, is over as
/// `ended`: the fix ends so by its number, and a dropped one has the live
/// base place wait on its caller.
#[derive(Clone, Debug)]
pub(crate) struct FixOver {
    pub of: FixOf,
    pub short: String,
    pub ended: FixEnded,
    /// How a dropped one ended, in the wait's words.
    pub how: &'static str,
}

impl Decides for FixOver {
    type Told = ();

    fn decide(&self, base: &mut HeldState, _: Seconds) -> Step<()> {
        let Some(fix) = base
            .fixes
            .iter_mut()
            .find(|fix| fix.number == self.of.number)
        else {
            return Step::Keep(());
        };
        if fix.ended != FixEnded::Live {
            return Step::Keep(());
        }
        fix.ended = self.ended.clone();
        if self.ended == FixEnded::Dropped && base.phase == Phase::Live {
            base.submission.waiting = Some(format!(
                "its fix {}, launched for {}, {}",
                self.short,
                cause_words(&self.of.cause),
                self.how
            ));
        }
        Step::Write(())
    }
}

/// Each earlier submission with no end known replaced by the one the merge
/// queue answered flume's submit with, so its withdrawal is flume's own;
/// the one whose entry `entry` the merge queue gave back is no earlier one,
/// and goes.
fn replaced_by(ours: &mut SubmissionHeld, entry: Option<&str>) {
    ours.earlier.retain(|one| Some(one.id.as_str()) != entry);
    for one in &mut ours.earlier {
        one.replaced = true;
    }
}

/// The merge queue's refusal of the place's submission held as its
/// verdict, the place waiting on its caller with the merge queue's words.
fn refuse(ours: &mut SubmissionHeld, reason: &str) {
    end_held_wait(ours);
    ours.verdict = Some(Verdict::Refused {
        reason: reason.into(),
    });
    ours.waiting = Some(format!("the merge queue refused the submission: {reason}"));
}

/// Ends the wait on a held landing, where the place waits on one, its
/// words with it; true where it did.
fn end_held_wait(ours: &mut SubmissionHeld) -> bool {
    if !ours.landing_refused {
        return false;
    }
    ours.landing_refused = false;
    ours.waiting = None;
    true
}

/// The kind's fix round decided in held state: the stage [`fix_round_of`]
/// reads, and every stage from it not reached again, counted as one
/// going-back against the last stage's bound, flume's default where it
/// sets none; past the bound, the place waits on its caller with `cause`
/// and the words
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
/// The fix round lets go of its stage's count, so it counts only what is
/// made after it, and leaves every later stage's as it stands. The stage
/// keeps `words`, which each fresh agent of it gets, past the bound too, so
/// a caller's retry of it has the newest; every later stage's are cleared,
/// and what a retry gave any of them that no agent read. The stage to
/// start; none past the bound.
fn fix_round(held: &mut HeldState, limit: u32, cause: &str, words: &str) -> Option<usize> {
    let allowed = held
        .place
        .kind
        .stages
        .last()?
        .send_back_limit
        .unwrap_or(limit);
    let target = fix_round_of(held)?;
    keeps_words(held, target, words);
    if held.submission.send_backs >= allowed {
        held.submission.waiting = Some(format!(
            "{cause}: {words}. The place went back {} times, as many as its kind allows",
            held.submission.send_backs
        ));
        return None;
    }
    held.submission.send_backs += 1;
    held.submission.waiting = None;
    held.submission.due = false;
    held.stages[target].counts = None;
    for stage in held.stages.iter_mut().skip(target) {
        stage.state = StageState::NotReached;
        stage.room = None;
        stage.made_from = None;
    }
    held.current = Some(target);
    Some(target)
}

/// The stage at `target` keeps `words` for its next agent, and it and each
/// after it let go of what they kept.
fn keeps_words(held: &mut HeldState, target: usize, words: &str) {
    for stage in held.stages.iter_mut().skip(target) {
        stage.sent_back = None;
        stage.untaken = None;
    }
    held.stages[target].sent_back = Some(words.to_string());
}

/// Why `held` takes nothing in now, none where it may: its work is over,
/// the merge queue has its submission, or a fix of its is live.
fn no_take(held: &HeldState) -> Option<String> {
    let place = &held.place.id;
    if held.phase != Phase::Live {
        return Some(format!(
            "the work of the base place {place} is over, so it takes nothing in (63, 212)"
        ));
    }
    if queue_has(held) {
        let id = held
            .submission
            .id
            .as_ref()
            .map(|id| format!(" #{id}"))
            .unwrap_or_default();
        return Some(format!(
            "the base place {place}'s submission{id} is open, so it takes nothing in until the merge queue decides it (111, 212)"
        ));
    }
    if let Some(fix) = held.fixes.iter().find(|fix| fix.ended == FixEnded::Live) {
        return Some(format!(
            "the base place {place}'s fix {} is live, so it takes nothing in until the fix ends (203, 212)",
            fix.place
        ));
    }
    None
}

/// The base's revision a take took, as its record gives it: the revision
/// its conflict was found at; none where the record says none.
fn taken_at(state: &SubmissionState) -> Option<Revision> {
    match state {
        SubmissionState::Conflict { base, .. } => base.clone(),
        _ => None,
    }
}

/// Holds what the take came to in the base place's held state, in the
/// write that acts on it: a landing the forge refused keeps the take open
/// with its words; a verdict is held, and a conflict or a failure decides
/// the fix the base place's kind names as a submission's decides it, once
/// for the take and counting toward the kind's bound, or, as `when` says,
/// marks the fix to wait for the first settle that may launch it, or
/// launches none where what the take met is over; or, where its kind names
/// none, has the base place wait on its caller with words naming the take
/// and the merge queue's words. The fix to launch after, by its number,
/// with what found it.
fn hold_outcome(
    held: &mut HeldState,
    outcome: Taken,
    limit: u32,
    now: Seconds,
    places: &FixPlaces,
    when: &FixWhen,
) -> Option<(u32, Found)> {
    let (verdict, onto, with) = match outcome {
        Taken::Held(words) => {
            held.take.held = Some(words);
            return None;
        }
        Taken::Refused(reason) => (Verdict::Refused { reason }, None, vec![]),
        Taken::Decided(verdict, onto) => (verdict, onto, vec![]),
        Taken::Contested(verdict, onto, with) => (verdict, onto, with),
    };
    held.take.held = None;
    held.take.verdict = Some(verdict.clone());
    // The revision a conflict was found at is what a fix that waits takes,
    // and what its wait ends by.
    if let (Verdict::Conflict { .. }, Some(onto)) = (&verdict, &onto) {
        held.take.revision = Some(onto.clone());
    }
    if held.phase != Phase::Live {
        return None;
    }
    let take = &held.take;
    let onto = onto.or_else(|| take.revision.clone());
    let submission = take.id.clone().unwrap_or_default();
    // A conflict that names entries in the branch's own queue waits on
    // them, and launches nothing in this write
    // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    if let (Verdict::Conflict { files, words }, false) = (&verdict, with.is_empty()) {
        held.contested = Some(ContestedHeld {
            cause: FixCause::TakeConflicted { submission },
            queue: held.place.branch.clone(),
            with,
            onto,
            files: files.clone(),
            words: words.clone(),
            since: now,
        });
        return None;
    }
    if *when == FixWhen::Over {
        return None;
    }
    let found = Found::take(
        &held.place,
        take.takes,
        &submission,
        &verdict,
        onto.as_ref(),
    )?;
    if held.place.fixes_as.is_none() {
        held.submission.waiting = Some(found.said);
        return None;
    }
    // A take conflicts while a change on the branch works, since the merge
    // queue takes each landing on the base: its fix waits for the places
    // on the branch
    // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    if *when == FixWhen::Waits {
        held.take.fix_waits = true;
        return None;
    }
    let number = decide(held, &found, limit, now, &|name| places.of(name))?;
    Some((number, found))
}

/// Whether two forecasts are one for holding: the same outcome, clear,
/// in conflict with the base, in conflict with entries queued ahead, or
/// unread, at the same head and base's revision.
fn same_forecast(was: &Forecast, now: &Forecast) -> bool {
    let outcome = |forecast: &Forecast| match forecast {
        Forecast::Clear { .. } => 0,
        Forecast::Conflict { entries, .. } if entries.is_empty() => 1,
        Forecast::Conflict { .. } => 2,
        Forecast::CouldNotRead { .. } => 3,
    };
    outcome(was) == outcome(now) && was.formed() == now.formed()
}

/// The landing of each of `landed` as a wait's words name it, by its
/// commit in `commits`, in the same order.
fn landings_named(landed: &[Contester], commits: &[Revision]) -> String {
    and_list(
        landed
            .iter()
            .zip(commits)
            .map(|(entry, commit)| format!("the landing of {} at {commit}", entry.named()))
            .collect(),
    )
}
