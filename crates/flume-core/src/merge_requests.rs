//! flume host doing each request to merge a base place's branch that
//! flume's store holds: made by `v9.MergeRequested`, by the place's launch
//! and a number, and taken back by `v9.MergeCancelRequested`. The host that
//! holds the place submits it once, as its caller's retry of the submission
//! does, and says what became of the request by `v9.MergeStatusChanged`
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
//!
//! The store's events are the only record of a request, and the place holds
//! nothing of it. What a stop cut off is read again from the store and the
//! merge queue: a request with no status whose submission the merge queue
//! has is `queued`, and nothing more is submitted. The place's own record
//! of the ask, `v10.RetryRequested`, names the request as its cause, so one
//! whose submission was made and decided before its status is said as it
//! ended, and is never submitted again
//! (every-act-of-flume-is-safe-to-repeat,
//! an-act-is-done-only-after-its-event-is-committed,
//! an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
//!
//! flume submits nothing again on its own. Where a fix moved the branch
//! past the commit that the caller judged, the request ends `head-changed`,
//! and its caller asks under the next number.

use crate::acts::{Answering, Submitted};
use crate::base::{base_place, queue_has};
use crate::joined::SharedState;
use crate::launch::and_list;
use crate::launch_ids::{stands_by, unfit};
use crate::machine::asks::requests::MergeStatusSaid;
use crate::machine::words::of_host;
use crate::status::waiting_on;
use crate::submit::refusal;
use crate::unread::short_of;
use crate::{Answer, Engine};
use flume_events::v10;
use flume_seams::*;

/// The reason of a request that was canceled after its place landed.
const LANDED_FIRST: &str = "The merge came before the cancel.";

/// One run of the requests to merge of a store: each status written, by its
/// request's launch and number; the words of what could not be read, done or
/// written; and each request left for a later run or for the host that holds
/// its place, by its launch and number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergesDone {
    pub said: Vec<(String, i64, MergeStatusFacts)>,
    pub refused: Vec<String>,
    pub left: Vec<(String, i64)>,
}

/// What the caller of `flume merge` asks of a request: that the base place
/// merges at the commit that the caller judged, or the request taken back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeAsk {
    At(Revision),
    Cancel,
}

/// What flume host makes of one request.
enum Outcome {
    /// Nothing is to say now, and a later run reads the request again.
    Left,
    /// Something could not be read or done, and a later run tries again.
    Unread(String),
    /// The request has this status, written in the queue of the place `at`
    /// where one stands here.
    Said { said: Said, at: Option<PlaceId> },
}

/// A status, as flume says it before its time and its place.
struct Said {
    status: MergeStatusWord,
    active_places: Vec<String>,
    head: Option<String>,
    reason: Option<String>,
}

impl Said {
    fn new(status: MergeStatusWord) -> Said {
        Said {
            status,
            active_places: vec![],
            head: None,
            reason: None,
        }
    }

    fn because(self, reason: impl Into<String>) -> Said {
        Said {
            reason: Some(reason.into()),
            ..self
        }
    }

    fn at(self, head: &Revision) -> Said {
        Said {
            head: Some(head.to_string()),
            ..self
        }
    }
}

/// How the work of a request's place ended, as the place or the store says
/// it.
struct Over {
    landed: bool,
    /// The end's own words, none where it has none.
    words: Option<String>,
}

/// Whether the place of `facts` is of the launch `launch`, by the id that
/// its caller gave it, or its lease's.
pub(crate) fn of_launch(facts: &PlaceFacts, launch: &str) -> bool {
    match &facts.launch.launch_id {
        Some(id) => id == launch,
        None => facts
            .lease
            .as_ref()
            .is_some_and(|lease| lease.launch == launch),
    }
}

/// That the work of the place `name` ended as `over` says.
fn over_words(name: &str, over: &Over) -> String {
    match &over.words {
        Some(words) => format!("the work of the place {name} is over: {words}"),
        None => format!("the work of the place {name} is over"),
    }
}

/// That the branch of `place` stands at `head`, not at the commit that the
/// request names.
fn moved(place: &PlaceRecord, head: &Revision, asked: &str) -> Said {
    Said::new(MergeStatusWord::HeadChanged)
        .at(head)
        .because(format!(
            "the branch {} stands at {head}, and the request names {asked}",
            place.branch
        ))
}

/// Whether a submission in the merge queue may be of `request`, which its
/// caller took back: it is `queued`, or a stop may have cut its first status
/// off, or its status after `blocked`, before flume wrote it.
fn may_be_queued(request: &MergeRequestFacts) -> bool {
    request.status().is_none_or(|newest| {
        matches!(
            newest.status,
            MergeStatusWord::Queued | MergeStatusWord::Blocked
        )
    })
}

/// Whether the submission in the merge queue is another request's too, one
/// of `every` that stands `queued` and that nobody took back: one with a
/// higher number than `request`'s, or any other where flume never said that
/// `request` was queued. So its cancel withdraws nothing of that one.
fn another_is_queued(request: &MergeRequestFacts, every: &[MergeRequestFacts]) -> bool {
    let queued = request.is(MergeStatusWord::Queued);
    every.iter().any(|other| {
        other.launch == request.launch
            && !other.canceled
            && other.is(MergeStatusWord::Queued)
            && (other.request_number > request.request_number
                || !queued && other.request_number != request.request_number)
    })
}

/// What the cause of each ask for a submission by the request
/// `request_number` of `launch` begins with. What follows it is the ask's
/// own, since no two asks have one id.
fn asked_by(launch: &str, request_number: i64) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(format!("merge {request_number} {launch}").as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{}-", &hex[..32])
}

/// Whether `events`, a place's in the store's order, hold a submission that
/// was asked for by a cause that begins with `asker`: one that the merge
/// queue answered, its refusal among them, before anyone else asked.
fn submitted_by(asker: &str, events: &[Event]) -> bool {
    let (mut asked, mut submits) = (false, 0);
    for event in events {
        let submit = match event {
            Event::RetryRequested(of)
                if matches!(of.retry_target, v10::RetryTarget::Submission) =>
            {
                asked = of.cause.starts_with(asker);
                continue;
            }
            Event::SubmissionQueued(of) => *of.submission_number,
            // One that the merge queue refused as it was asked has its end
            // alone.
            Event::SubmissionEnded(of) => *of.submission_number,
            _ => continue,
        };
        // The end of an earlier submission is no new one.
        if submit > submits {
            submits = submit;
            if asked {
                return true;
            }
        }
    }
    false
}

impl Engine {
    /// The request `number` to merge the base place of `launch`, asked or
    /// taken back as `ask` says: its event committed to the store of
    /// `drive`, which may be left out on a host that serves one drive, and
    /// the store's requests then done as flume host does those that the
    /// cloud's sync brings. The same number asked again is the same request
    /// (every-act-of-flume-is-safe-to-repeat). It answers the request with
    /// its statuses, whatever they are, once the store holds the event; what
    /// could not be done then waits for flume host's next run. It is refused
    /// where the store speaks no version that holds a request, or takes no
    /// event.
    pub fn merge(&self, launch: &str, number: i64, ask: &MergeAsk, drive: Option<&str>) -> Answer {
        if let Some(why) = unfit(launch) {
            return Answer::refused(why);
        }
        let drive = match self.one_drive(drive, "a request to merge is held in one drive's store") {
            Ok(drive) => drive,
            Err(why) => return Answer::refused(why),
        };
        let store = &*self.drives.store(&drive);
        if !store.speaks(MERGES) {
            return Answer::refused(format!(
                "the store of the drive {drive} does not take version {MERGES} of flume's events"
            ));
        }
        let at = rfc3339_of(self.host.now());
        let event = match ask {
            MergeAsk::At(head) => merge_requested_event(launch, number, &head.to_string(), &at),
            MergeAsk::Cancel => merge_cancel_requested_event(launch, number, &at),
        };
        if let Err(why) = store.commit(std::slice::from_ref(&event)) {
            return Answer::refused(format!(
                "flume's store {} of the drive {drive} did not take the request {number} to \
                 merge the launch {launch}: {why}",
                store.id()
            ));
        }
        // The store holds the event, so what follows refuses nothing: flume
        // host's lead does what is left, and says why it could not.
        let _ = self.answer_merges(&drive);
        // A store that syncs gives an event only once the cloud confirms it,
        // so the request is as the event alone makes it until then.
        let asked = MergeRequests::of([&event]).get(launch, number).cloned();
        let held = store.merge_requests().ok().and_then(|requests| {
            requests
                .into_iter()
                .find(|request| request.launch == launch && request.request_number == number)
        });
        let request = match (held, asked) {
            (Some(held), Some(asked)) => MergeRequestFacts {
                canceled: held.canceled || asked.canceled,
                ..held
            },
            (Some(request), None) | (None, Some(request)) => request,
            (None, None) => {
                return Answer::refused(format!(
                    "the request {number} to merge the launch {launch} makes no request"
                ))
            }
        };
        Answer::Merge { drive, request }
    }

    /// Does each request to merge that flume's store of the drive `of` holds
    /// open, and says how each `queued` one ended, one at a time in the
    /// store's settled order. A request of a place that another host
    /// registered is left to it. It answers each status written, the words
    /// of what could not be read, done or written, and each request left; or
    /// why the store's requests cannot be read.
    pub fn answer_merges(&self, of: &str) -> Result<MergesDone, String> {
        let drive = &*self.drives.store(of);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let every = drive.merge_requests().map_err(unread)?;
        let mut done = MergesDone::default();
        for request in &every {
            if !request.open && !request.is(MergeStatusWord::Queued) {
                continue;
            }
            let (launch, number) = (&request.launch, request.request_number);
            let waits = |why: String| {
                format!("the request {number} to merge the launch {launch} waits for the next run: {why}")
            };
            let stored = match drive.places() {
                Ok(places) => places
                    .into_iter()
                    .filter(|facts| of_launch(facts, launch))
                    .max_by_key(stands_by),
                Err(why) => return Err(unread(why)),
            };
            let (said, at) = match self.merge_of(of, request, &every, stored.as_ref()) {
                Outcome::Left => {
                    done.left.push((launch.clone(), number));
                    continue;
                }
                Outcome::Unread(why) => {
                    done.refused.push(waits(why));
                    done.left.push((launch.clone(), number));
                    continue;
                }
                Outcome::Said { said, at } => (said, at),
            };
            let status = MergeStatusFacts {
                status: said.status,
                place: stored.map(|facts| facts.id),
                active_places: said.active_places,
                head: said.head,
                reason: said
                    .reason
                    .map(|reason| of_host(&reason, self.host.login("HOME"))),
                at: rfc3339_of(self.host.now()),
            };
            // One that the store holds as its newest already: the request,
            // asked again after `blocked`, is still blocked.
            if request
                .status()
                .is_some_and(|newest| newest.says_as(&status))
            {
                done.left.push((launch.clone(), number));
                continue;
            }
            match self.say_merge(drive, request, &status, at.as_ref()) {
                Ok(()) => done.said.push((launch.clone(), number, status)),
                Err(why) => {
                    done.refused.push(waits(format!(
                        "flume's store {} refused its status {}: {why}",
                        drive.id(),
                        status.status.word()
                    )));
                    done.left.push((launch.clone(), number));
                }
            }
        }
        Ok(done)
    }

    /// Writes `status` of `request`: in a turn of the place `at` where it
    /// stands here, else by the store's own commit
    /// (flume-host-decides-each-places-events-in-turn).
    fn say_merge(
        &self,
        drive: &dyn DriveStore,
        request: &MergeRequestFacts,
        status: &MergeStatusFacts,
        at: Option<&PlaceId>,
    ) -> Result<(), String> {
        let (launch, request_number) = (&request.launch, request.request_number);
        if let Some(place) = at {
            let said = MergeStatusSaid {
                launch: launch.clone(),
                request_number,
                status: status.clone(),
            };
            if self.ask_or_why(place, said)?.is_some() {
                return Ok(());
            }
        }
        drive.commit(&[status.event(launch, request_number)])?;
        Ok(())
    }

    /// What flume host makes of `request`, one of `every` request of the
    /// store of the drive `of`, whose launch's place that store gives as
    /// `stored`.
    fn merge_of(
        &self,
        of: &str,
        request: &MergeRequestFacts,
        every: &[MergeRequestFacts],
        stored: Option<&PlaceFacts>,
    ) -> Outcome {
        let beside = |said| Outcome::Said { said, at: None };
        // The store orders a launch before each request that names it, so
        // each host can say that nobody made it.
        let Some(stored) = stored else {
            return beside(match (request.canceled, never_made(request)) {
                (true, Some(said)) => said,
                (true, None) => Said::new(MergeStatusWord::Canceled),
                (false, _) => Said::new(MergeStatusWord::Rejected).because(format!(
                    "flume's store holds no place of the launch {}",
                    request.launch
                )),
            });
        };
        let held = match self.held_here(of, &stored.id) {
            Ok(held) => held,
            Err(why) => return Outcome::Unread(why),
        };
        let Some(held) = held else {
            return match self.registered_here(of, &stored.id) {
                Ok(true) => match &stored.ended {
                    Some(ended) => beside(self.over_said(request, stored, &over_of(ended))),
                    None => Outcome::Left,
                },
                Ok(false) => Outcome::Left,
                Err(why) => Outcome::Unread(why),
            };
        };
        if request.canceled {
            return self.taken_back(of, request, every, stored, held);
        }
        if request.is(MergeStatusWord::Queued) && !request.open {
            return self.queued_ended(request, stored, &held);
        }
        self.merge_asked(of, request, stored, held)
    }

    /// The status of `request`, whose place `stored` has its work over as
    /// `over` says.
    fn over_said(&self, request: &MergeRequestFacts, stored: &PlaceFacts, over: &Over) -> Said {
        let words = || over_words(&short_of(&stored.launch), over);
        if request.canceled {
            return match never_made(request) {
                Some(said) => said,
                None if over.landed => Said::new(MergeStatusWord::Merged).because(LANDED_FIRST),
                None => Said::new(MergeStatusWord::Canceled),
            };
        }
        if over.landed {
            Said::new(MergeStatusWord::Merged)
        } else if request.is(MergeStatusWord::Queued) {
            Said::new(MergeStatusWord::Failed).because(words())
        } else {
            Said::new(MergeStatusWord::Rejected).because(words())
        }
    }

    /// How the work of the place `held` ended, none while it stands: the
    /// words are its end's in the store, where that holds one.
    fn over_here(held: &HeldState, stored: &PlaceFacts) -> Option<Over> {
        let over = match &held.phase {
            Phase::Making { .. } | Phase::Live => return None,
            Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
                over
            }
        };
        let ended = stored.ended.as_ref();
        Some(Over {
            landed: matches!(over, flume_seams::Over::Landed { .. }),
            words: ended
                .and_then(|ended| ended.reason.clone())
                .or_else(|| Some(over.word().to_string())),
        })
    }

    /// Does `request`, open and not taken back, of the place `held`: submits
    /// it as its caller's retry does, where the place is a base place that
    /// stands, no place on its branch is live, its take is not open and its
    /// branch stands at the request's commit. Where the merge queue has its
    /// submission at that commit already, it submits nothing. Nor does it
    /// where the place's events hold a submission that this request asked
    /// for: a stop or a refused write kept its status from the store, and it
    /// is said as that submission stands or ended
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    fn merge_asked(
        &self,
        of: &str,
        request: &MergeRequestFacts,
        stored: &PlaceFacts,
        held: SharedState,
    ) -> Outcome {
        let id = held.place.id.clone();
        let said = |said| Outcome::Said {
            said,
            at: Some(id.clone()),
        };
        if !base_place(&held.place.kind) {
            return said(Said::new(MergeStatusWord::Rejected).because(format!(
                "the place {} is no base place, and only a base place's branch is merged by a request",
                held.place.short()
            )));
        }
        if let Some(over) = Self::over_here(&held, stored) {
            return said(self.over_said(request, stored, &over));
        }
        if matches!(held.phase, Phase::Making { .. }) {
            return Outcome::Left;
        }
        self.settle_acting(&id);
        let held = match self.held_here(of, &stored.id) {
            Ok(Some(held)) if held.phase == Phase::Live => held,
            Ok(_) => return Outcome::Left,
            Err(why) => return Outcome::Unread(why),
        };
        let Some(asked) = request.head.as_deref() else {
            return Outcome::Left;
        };
        // A submit that is being made, or that a stop cut off, is not known
        // yet.
        if held.submission.submitting || held.submission.cut_off {
            return Outcome::Left;
        }
        let asker = asked_by(&request.launch, request.request_number);
        match self.drives.store(of).events_of(&stored.id) {
            Ok(events) if submitted_by(&asker, &events) => {
                return self.submitted_before(request, asked, stored, &held);
            }
            Ok(_) => {}
            Err(why) => return Outcome::Unread(why),
        }
        let queued = queue_has(&held);
        if !queued {
            let on_branch = self.on_branch(&held.place);
            if !on_branch.is_empty() {
                return said(self.blocked(&held.place, &on_branch));
            }
            if held.take.open() {
                return Outcome::Left;
            }
        }
        let head = match self.branch_head_of(&held) {
            Ok(head) => head,
            Err(why) => return Outcome::Unread(why),
        };
        if head.0 != asked {
            return said(moved(&held.place, &head, asked));
        }
        if queued {
            return said(Said::new(MergeStatusWord::Queued).at(&head));
        }
        let cause = format!("{asker}{}", self.new_id(16));
        match self.submit_base(&held, &cause, None, false, &Answering::default()) {
            Submitted::Made => match self.landed_since(of, stored) {
                Ok(true) => Outcome::Said {
                    said: Said::new(MergeStatusWord::Merged),
                    at: Some(id),
                },
                Ok(false) => said(Said::new(MergeStatusWord::Queued).at(&head)),
                Err(why) => Outcome::Unread(why),
            },
            Submitted::Refused(words) => said(
                Said::new(MergeStatusWord::Rejected)
                    .at(&head)
                    .because(words),
            ),
            Submitted::NotMade(why) | Submitted::NotKnown(why) => Outcome::Unread(why),
        }
    }

    /// What `request` came to, whose submission at the commit `asked` was
    /// made before its status was written: refused, or ended as a `queued`
    /// one ends, and otherwise `queued`, since the merge queue, a fix or a
    /// named entry still works for it.
    fn submitted_before(
        &self,
        request: &MergeRequestFacts,
        asked: &str,
        stored: &PlaceFacts,
        held: &HeldState,
    ) -> Outcome {
        let said = |status| Said {
            head: Some(asked.to_string()),
            ..Said::new(status)
        };
        let at = Some(held.place.id.clone());
        if let Some(words) = refusal(held) {
            return Outcome::Said {
                said: said(MergeStatusWord::Rejected).because(words),
                at,
            };
        }
        match self.queued_ended(request, stored, held) {
            Outcome::Left => Outcome::Said {
                said: said(MergeStatusWord::Queued),
                at,
            },
            ended => ended,
        }
    }

    /// That the places `on_branch` stand on the branch of `place`: each by
    /// its id in the store, and by its name in the reason.
    fn blocked(&self, place: &PlaceRecord, on_branch: &[PlaceId]) -> Said {
        let name = |id: &PlaceId| {
            let path = id.to_string();
            path.rsplit('/').next().unwrap_or(&path).to_string()
        };
        Said {
            active_places: on_branch
                .iter()
                .filter_map(|id| self.store.id_of(id))
                .collect(),
            ..Said::new(MergeStatusWord::Blocked).because(format!(
                "the branch {} is merged once no place on it is live, and {} {}",
                place.branch,
                and_list(on_branch.iter().map(name).collect()),
                if on_branch.len() == 1 { "is" } else { "are" }
            ))
        }
    }

    /// The commit of the base place `held` that a submit sends now, or why
    /// none may be sent or it cannot be read
    /// ([`crate::sending::may_send`]).
    fn branch_head_of(&self, held: &HeldState) -> Result<Revision, String> {
        let place = &held.place;
        let may = crate::sending::may_send(held)?;
        let unread = |why: String| {
            format!(
                "the head of the branch {} cannot be read: {why}",
                place.branch
            )
        };
        let queue = self
            .bound(place)
            .map_err(unread)?
            .merge_queue
            .ok_or_else(|| unread("its repository binds no merge queue".into()))?;
        let head = self.commit_to_send(may, place, &*queue)?;
        Ok(crate::submit::sent(&head).clone())
    }

    /// Whether the work of the place `stored` landed by now, as this host
    /// holds it, or as the store does where this host let it go.
    fn landed_since(&self, of: &str, stored: &PlaceFacts) -> Result<bool, String> {
        if let Some(held) = self.held_here(of, &stored.id)? {
            return Ok(Self::over_here(&held, stored).is_some_and(|over| over.landed));
        }
        let now = self.drives.store(of).place(&stored.id)?;
        Ok(now
            .and_then(|facts| facts.ended)
            .is_some_and(|ended| over_of(&ended).landed))
    }

    /// How `request`, submitted and not taken back, ended. It is left while
    /// the merge queue has the submission, and while a take, a fix, a named
    /// entry or a place on the branch still works for it. Once the place
    /// waits on its caller, it ended: `head-changed` where the branch moved
    /// past the request's commit, else `failed` with the wait's words.
    fn queued_ended(
        &self,
        request: &MergeRequestFacts,
        stored: &PlaceFacts,
        held: &HeldState,
    ) -> Outcome {
        let said = |said| Outcome::Said {
            said,
            at: Some(held.place.id.clone()),
        };
        if let Some(over) = Self::over_here(held, stored) {
            return said(self.over_said(request, stored, &over));
        }
        let fix_live = held.fixes.iter().any(|fix| fix.ended == FixEnded::Live);
        if held.phase != Phase::Live
            || queue_has(held)
            || held.take.open()
            || held.contested.is_some()
            || fix_live
        {
            return Outcome::Left;
        }
        let Some(waiting) = waiting_on(held, self.on_branch_count(held)) else {
            return Outcome::Left;
        };
        let head = match self.branch_head_of(held) {
            Ok(head) => head,
            Err(why) => return Outcome::Unread(why),
        };
        match request.head.as_deref() {
            Some(asked) if head.0 != asked => said(moved(&held.place, &head, asked)),
            _ => {
                let words = waiting.words.clone().unwrap_or_else(|| {
                    format!(
                        "the place {} waits on {}",
                        held.place.short(),
                        waiting.move_words()
                    )
                });
                said(Said::new(MergeStatusWord::Failed).at(&head).because(words))
            }
        }
    }

    /// Takes `request` back, which its caller canceled: withdraws the
    /// submission where the merge queue has it for this request, and says
    /// `canceled` once the merge queue holds it no more, or `merged` where
    /// the place landed first. A cancel of a number that no request made, and
    /// one while another request stands `queued` for the submission,
    /// withdraws nothing.
    fn taken_back(
        &self,
        of: &str,
        request: &MergeRequestFacts,
        every: &[MergeRequestFacts],
        stored: &PlaceFacts,
        held: SharedState,
    ) -> Outcome {
        let id = held.place.id.clone();
        let said = |said| Outcome::Said {
            said,
            at: Some(id.clone()),
        };
        let canceled = || Said::new(MergeStatusWord::Canceled);
        if let Some(never) = never_made(request) {
            return said(never);
        }
        if !base_place(&held.place.kind) {
            return said(canceled());
        }
        if let Some(over) = Self::over_here(&held, stored) {
            return said(self.over_said(request, stored, &over));
        }
        if !queue_has(&held) || !may_be_queued(request) || another_is_queued(request, every) {
            return said(canceled());
        }
        // A submit that is being made, one that a stop cut off, and one that
        // no intake took in have no entry to withdraw yet.
        let submission = &held.submission;
        let Some(entry) = submission
            .id
            .as_ref()
            .filter(|_| !submission.submitting && !submission.cut_off)
        else {
            return Outcome::Left;
        };
        let queue = match self.bound(&held.place).map(|bound| bound.merge_queue) {
            Ok(Some(queue)) => queue,
            Ok(None) => return Outcome::Unread("its repository binds no merge queue".into()),
            Err(why) => return Outcome::Unread(why),
        };
        match queue.withdraw(&held.place.repository, &held.place.base, entry) {
            Withdrawal::Withdrawn | Withdrawal::Decided => {}
            Withdrawal::Asked => return Outcome::Left,
            Withdrawal::Refused { reason } => {
                return Outcome::Unread(format!(
                    "the merge queue did not withdraw #{entry} of {}: {reason}",
                    held.place.base
                ))
            }
        }
        // The place's own outcome is recorded before the request's status.
        self.settle_place(&id);
        match self.landed_since(of, stored) {
            Ok(true) => {
                return said(Said::new(MergeStatusWord::Merged).because(LANDED_FIRST));
            }
            Ok(false) => {}
            Err(why) => return Outcome::Unread(why),
        }
        match self.held_here(of, &stored.id) {
            Ok(Some(held)) if held.phase == Phase::Live && queue_has(&held) => Outcome::Left,
            Ok(_) => said(canceled()),
            Err(why) => Outcome::Unread(why),
        }
    }
}

/// That flume took no such request, for a cancel of a number that no
/// request made; none for any other.
fn never_made(request: &MergeRequestFacts) -> Option<Said> {
    (request.canceled && request.head.is_none()).then(|| {
        Said::new(MergeStatusWord::Canceled).because(format!(
            "Flume took no request {} of the launch {}.",
            request.request_number, request.launch
        ))
    })
}

/// How a place ended, as its store says it.
fn over_of(ended: &EndedFacts) -> Over {
    Over {
        landed: ended.outcome == "landed",
        words: ended.reason.clone().or_else(|| Some(ended.outcome.clone())),
    }
}
