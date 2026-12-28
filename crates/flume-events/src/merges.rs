//! What flume's store gives of each request to merge a base place's branch:
//! the fold of `v9.MergeRequested`, `v9.MergeCancelRequested` and
//! `v9.MergeStatusChanged`, in the store's order, into one
//! [`MergeRequestFacts`] for each launch and number, and the guard of a
//! commit's statuses
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live,
//! every-act-of-flume-is-safe-to-repeat).

use crate::{v9, Event};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// What became of a request to merge, by `v9.MergeStatusChanged`'s words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MergeStatusWord {
    /// The branch is in the merge queue.
    Queued,
    /// The request was taken back before it merged.
    Canceled,
    /// The branch landed.
    Merged,
    /// Nothing was queued, since places on the branch have not ended.
    Blocked,
    /// Nothing is queued, since the branch stands at another commit than
    /// the request names.
    HeadChanged,
    /// Nothing was queued, for the reason given.
    Rejected,
    /// The merge conflicted or failed, and the place waits on its caller.
    Failed,
}

impl MergeStatusWord {
    /// The word that the store's event has for it.
    pub fn word(self) -> &'static str {
        match self {
            MergeStatusWord::Queued => "queued",
            MergeStatusWord::Canceled => "canceled",
            MergeStatusWord::Merged => "merged",
            MergeStatusWord::Blocked => "blocked",
            MergeStatusWord::HeadChanged => "head-changed",
            MergeStatusWord::Rejected => "rejected",
            MergeStatusWord::Failed => "failed",
        }
    }

    /// Whether no status follows it: the request was taken back or landed.
    pub fn last(self) -> bool {
        matches!(self, MergeStatusWord::Canceled | MergeStatusWord::Merged)
    }

    fn of(status: &v9::MergeStatus) -> MergeStatusWord {
        match status {
            v9::MergeStatus::Queued => MergeStatusWord::Queued,
            v9::MergeStatus::Canceled => MergeStatusWord::Canceled,
            v9::MergeStatus::Merged => MergeStatusWord::Merged,
            v9::MergeStatus::Blocked => MergeStatusWord::Blocked,
            v9::MergeStatus::HeadChanged => MergeStatusWord::HeadChanged,
            v9::MergeStatus::Rejected => MergeStatusWord::Rejected,
            v9::MergeStatus::Failed => MergeStatusWord::Failed,
        }
    }
}

/// One status of a request to merge, as `v9.MergeStatusChanged` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeStatusFacts {
    pub status: MergeStatusWord,
    /// The base place, by its id, none where the host knows none for the
    /// launch.
    pub place: Option<String>,
    /// Each place on the branch that blocks the request, by its id: empty
    /// for every status but `blocked`.
    pub active_places: Vec<String>,
    /// Where the branch stood, none where flume knew no commit of it.
    pub head: Option<String>,
    /// flume's own words for the status.
    pub reason: Option<String>,
    pub at: String,
}

impl MergeStatusFacts {
    /// Whether `other` says what this status says, whatever its time.
    pub fn says_as(&self, other: &MergeStatusFacts) -> bool {
        let timeless = |facts: &MergeStatusFacts| MergeStatusFacts {
            at: String::new(),
            ..facts.clone()
        };
        timeless(self) == timeless(other)
    }

    /// `v9.MergeStatusChanged` of the request `request_number` of `launch`.
    pub fn event(&self, launch: &str, request_number: i64) -> Event {
        made::<v9::MergeStatusChanged>(json!({
            "launch": launch,
            "request_number": request_number,
            "status": self.status,
            "place": self.place,
            "active_places": self.active_places,
            "head": self.head,
            "reason": self.reason,
            "at": self.at,
        }))
    }

    fn of(changed: &v9::MergeStatusChanged) -> MergeStatusFacts {
        MergeStatusFacts {
            status: MergeStatusWord::of(&changed.status),
            place: changed.place.clone(),
            active_places: changed
                .active_places
                .iter()
                .map(|place| place.0.clone())
                .collect(),
            head: changed.head.clone(),
            reason: changed.reason.clone(),
            at: changed.at.0.clone(),
        }
    }
}

/// A request to merge a base place's branch, by its launch and its number,
/// with each status of it in the store's order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeRequestFacts {
    pub launch: String,
    pub request_number: i64,
    /// The commit that the caller judged, as the request that stands names
    /// it: none where the store holds a cancel alone.
    pub head: Option<String>,
    /// The time of the event that opened it last.
    pub at: String,
    /// Whether its caller took it back.
    pub canceled: bool,
    /// Whether it waits for a host to do it.
    pub open: bool,
    pub statuses: Vec<MergeStatusFacts>,
}

impl MergeRequestFacts {
    /// Its newest status, which stands.
    pub fn status(&self) -> Option<&MergeStatusFacts> {
        self.statuses.last()
    }

    /// Whether its newest status is `word`.
    pub fn is(&self, word: MergeStatusWord) -> bool {
        self.status().is_some_and(|newest| newest.status == word)
    }

    /// Whether no status can follow its newest.
    fn over(&self) -> bool {
        self.status().is_some_and(|newest| newest.status.last())
    }
}

/// `v9.MergeRequested` of the request `request_number` of `launch`, at the
/// commit `head`, asked at `at`.
pub fn merge_requested_event(launch: &str, request_number: i64, head: &str, at: &str) -> Event {
    made::<v9::MergeRequested>(json!({
        "launch": launch,
        "request_number": request_number,
        "head": head,
        "at": at,
    }))
}

/// `v9.MergeCancelRequested` of the request `request_number` of `launch`,
/// asked at `at`.
pub fn merge_cancel_requested_event(launch: &str, request_number: i64, at: &str) -> Event {
    made::<v9::MergeCancelRequested>(json!({
        "launch": launch,
        "request_number": request_number,
        "at": at,
    }))
}

fn made<T: livestore_schema::Event + Into<Event>>(fields: Value) -> Event {
    serde_json::from_value::<T>(fields)
        .map(Into::into)
        .unwrap_or_else(|why| panic!("a merge request's facts make no {}: {why}", T::NAME))
}

/// The requests to merge that the store's events make, in the order of the
/// first event of each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeRequests {
    requests: Vec<MergeRequestFacts>,
}

impl MergeRequests {
    /// The requests that `events` make, in the store's order. Every event
    /// but the three of a request changes nothing.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> MergeRequests {
        let mut requests = MergeRequests::default();
        for event in events {
            requests.apply(event);
        }
        requests
    }

    /// The requests, in the order of the first event of each.
    pub fn requests(&self) -> Vec<MergeRequestFacts> {
        self.requests.clone()
    }

    /// The request `request_number` of `launch`, where an event made it.
    pub fn get(&self, launch: &str, request_number: i64) -> Option<&MergeRequestFacts> {
        self.requests
            .iter()
            .find(|held| held.launch == launch && held.request_number == request_number)
    }

    fn get_mut(&mut self, launch: &str, request_number: i64) -> Option<&mut MergeRequestFacts> {
        self.requests
            .iter_mut()
            .find(|held| held.launch == launch && held.request_number == request_number)
    }

    /// The fold of one event:
    ///
    /// - The first `MergeRequested` of a number opens the request at its
    ///   commit and its time, and so does one after a `blocked`, unless the
    ///   request is canceled. Any other changes nothing, but a number that
    ///   only a cancel made takes its commit.
    /// - `MergeCancelRequested` marks the request canceled, and opens it
    ///   unless it is `canceled` or `merged` already.
    /// - `MergeStatusChanged` adds the status. The request is open no more,
    ///   unless it is canceled and the status is not its last.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::MergeRequested(asked) => {
                let (head, at) = (asked.head.0.clone(), asked.at.0.clone());
                match self.get_mut(&asked.launch, asked.request_number.0) {
                    None => self.requests.push(MergeRequestFacts {
                        launch: asked.launch.0.clone(),
                        request_number: asked.request_number.0,
                        head: Some(head),
                        at,
                        canceled: false,
                        open: true,
                        statuses: vec![],
                    }),
                    Some(held) if held.canceled => {
                        held.head.get_or_insert(head);
                    }
                    Some(held) if !held.open && held.is(MergeStatusWord::Blocked) => {
                        held.head = Some(head);
                        held.at = at;
                        held.open = true;
                    }
                    Some(_) => {}
                }
            }
            Event::MergeCancelRequested(asked) => {
                let at = asked.at.0.clone();
                match self.get_mut(&asked.launch, asked.request_number.0) {
                    None => self.requests.push(MergeRequestFacts {
                        launch: asked.launch.0.clone(),
                        request_number: asked.request_number.0,
                        head: None,
                        at,
                        canceled: true,
                        open: true,
                        statuses: vec![],
                    }),
                    Some(held) if !held.canceled => {
                        held.canceled = true;
                        if !held.over() {
                            held.open = true;
                            held.at = at;
                        }
                    }
                    Some(_) => {}
                }
            }
            Event::MergeStatusChanged(changed) => {
                let Some(held) = self.get_mut(&changed.launch, changed.request_number.0) else {
                    return;
                };
                let status = MergeStatusFacts::of(changed);
                if !held.canceled || status.status.last() {
                    held.open = false;
                }
                held.statuses.push(status);
            }
            _ => {}
        }
    }

    /// The guard of a commit's statuses. It answers which of `events` the
    /// store takes, against `held`, the requests of the store's whole log,
    /// and the earlier events of the batch
    /// (every-act-of-flume-is-safe-to-repeat):
    ///
    /// - A status that says what its request's newest says, whatever its
    ///   time, is a repeat, and the guard drops it. It also drops one that
    ///   follows `canceled` or `merged`.
    /// - A status of a request that no event made refuses the whole batch,
    ///   naming the launch and the number.
    ///
    /// Every other event passes.
    pub fn admit(events: &[Event], held: &[MergeRequestFacts]) -> Result<Vec<Event>, String> {
        let mut working = MergeRequests {
            requests: held.to_vec(),
        };
        let mut taken = vec![];
        for event in events {
            if let Event::MergeStatusChanged(changed) = event {
                let (launch, number) = (changed.launch.as_str(), changed.request_number.0);
                let Some(request) = working.get(launch, number) else {
                    return Err(format!(
                        "flume's store holds no request {number} to merge the launch {launch}, so it takes no status of it"
                    ));
                };
                let status = MergeStatusFacts::of(changed);
                if request.over()
                    || request
                        .status()
                        .is_some_and(|newest| newest.says_as(&status))
                {
                    continue;
                }
            }
            working.apply(event);
            taken.push(event.clone());
        }
        Ok(taken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAUNCH: &str = "lch-1";
    const FIRST: &str = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
    const SECOND: &str = "1c6bd02e5cb1ce3f3f6f1c0fe8a2b1b0b40a1c55";

    fn at(minute: u8) -> String {
        format!("2026-12-27T10:{minute:02}:00Z")
    }

    fn requested(number: i64, head: &str, minute: u8) -> Event {
        merge_requested_event(LAUNCH, number, head, &at(minute))
    }

    fn canceled(number: i64, minute: u8) -> Event {
        merge_cancel_requested_event(LAUNCH, number, &at(minute))
    }

    fn status(word: MergeStatusWord, minute: u8) -> MergeStatusFacts {
        MergeStatusFacts {
            status: word,
            place: Some("0af7651916cd43dd8448eb211c80319c".into()),
            active_places: vec![],
            head: Some(FIRST.into()),
            reason: None,
            at: at(minute),
        }
    }

    fn said(number: i64, word: MergeStatusWord, minute: u8) -> Event {
        status(word, minute).event(LAUNCH, number)
    }

    /// The one request that `events` make: its head, its time, whether it
    /// is canceled, whether it is open, and its statuses' words.
    fn folded(events: &[Event]) -> (Option<String>, String, bool, bool, Vec<&'static str>) {
        for event in events {
            event.fits().expect("an event of the schema");
        }
        let [held] = &MergeRequests::of(events).requests()[..] else {
            panic!("the events make one request")
        };
        assert_eq!((held.launch.as_str(), held.request_number), (LAUNCH, 1));
        (
            held.head.clone(),
            held.at.clone(),
            held.canceled,
            held.open,
            held.statuses.iter().map(|one| one.status.word()).collect(),
        )
    }

    fn head(commit: &str) -> Option<String> {
        Some(commit.to_string())
    }

    #[test]
    fn a_merge_request_folds_by_its_number() {
        use MergeStatusWord::*;
        // The first request of its number opens it, and one like it, or at
        // another commit, is the same request.
        let mut events = vec![requested(1, FIRST, 1)];
        assert_eq!(folded(&events), (head(FIRST), at(1), false, true, vec![]));
        events.push(requested(1, SECOND, 2));
        assert_eq!(folded(&events), (head(FIRST), at(1), false, true, vec![]));

        // One after `blocked` opens it anew, at its commit.
        events.push(said(1, Blocked, 3));
        let blocked = vec!["blocked"];
        assert_eq!(
            folded(&events),
            (head(FIRST), at(1), false, false, blocked.clone())
        );
        events.push(requested(1, SECOND, 4));
        assert_eq!(
            folded(&events),
            (head(SECOND), at(4), false, true, blocked.clone())
        );

        // One after any other status changes nothing.
        for word in [Queued, HeadChanged, Rejected, Failed, Merged] {
            let events = [
                requested(1, FIRST, 1),
                said(1, word, 2),
                requested(1, SECOND, 3),
            ];
            assert_eq!(
                folded(&events),
                (head(FIRST), at(1), false, false, vec![word.word()])
            );
        }

        // A cancel opens the request, which a status that is not its last
        // leaves open, and a second cancel is the first.
        events.push(said(1, Queued, 5));
        events.push(canceled(1, 6));
        events.push(canceled(1, 7));
        let queued = vec!["blocked", "queued"];
        assert_eq!(folded(&events), (head(SECOND), at(6), true, true, queued));
        events.push(said(1, HeadChanged, 8));
        assert!(folded(&events).3, "it waits for its last status");
        events.push(said(1, Canceled, 9));
        assert!(!folded(&events).3);
        events.push(canceled(1, 10));
        events.push(requested(1, FIRST, 11));
        assert_eq!(
            folded(&events),
            (
                head(SECOND),
                at(6),
                true,
                false,
                vec!["blocked", "queued", "head-changed", "canceled"]
            )
        );

        // A cancel after the landing opens nothing.
        let events = [requested(1, FIRST, 1), said(1, Merged, 2), canceled(1, 3)];
        assert_eq!(
            folded(&events),
            (head(FIRST), at(1), true, false, vec!["merged"])
        );

        // A cancel alone makes the number, and the request that comes after
        // gives it no more than its commit.
        let mut events = vec![canceled(1, 1)];
        assert_eq!(folded(&events), (None, at(1), true, true, vec![]));
        events.push(said(1, Canceled, 2));
        events.push(requested(1, FIRST, 3));
        assert_eq!(
            folded(&events),
            (head(FIRST), at(1), true, false, vec!["canceled"])
        );

        // Each number of a launch is a request of its own, in the order of
        // its first event.
        let each = MergeRequests::of(&[requested(2, FIRST, 1), requested(1, FIRST, 2)]).requests();
        let numbers: Vec<i64> = each.iter().map(|held| held.request_number).collect();
        assert_eq!(numbers, [2, 1]);

        // The facts read back from their JSON as they were written.
        let written = serde_json::to_value(&each).expect("written");
        let back: Vec<MergeRequestFacts> = serde_json::from_value(written).expect("read back");
        assert_eq!(back, each);
    }

    #[test]
    fn a_status_is_admitted_once() {
        use MergeStatusWord::*;
        let names = |taken: Vec<Event>| -> Vec<&'static str> {
            MergeRequests::of(&taken)
                .get(LAUNCH, 1)
                .map(|held| held.statuses.iter().map(|one| one.status.word()).collect())
                .unwrap_or_default()
        };
        let batch = [
            requested(1, FIRST, 1),
            said(1, Queued, 2),
            said(1, Queued, 3),
            said(1, Canceled, 4),
            said(1, Queued, 5),
            said(1, Merged, 6),
        ];
        let taken = MergeRequests::admit(&batch, &[]).expect("taken");
        assert_eq!(taken.len(), 3);
        assert_eq!(names(taken), ["queued", "canceled"]);

        // The same against what the store holds, and a status that says
        // more than the newest is another.
        let held = MergeRequests::of(&batch[..2]).requests();
        let again = MergeRequests::admit(&[said(1, Queued, 9)], &held).expect("dropped");
        assert_eq!(again.len(), 0);
        let mut other = status(Queued, 9);
        other.head = Some(SECOND.into());
        let other = MergeRequests::admit(&[other.event(LAUNCH, 1)], &held).expect("taken");
        assert_eq!(other.len(), 1);

        // A cancel alone makes a number that takes a status.
        let of_cancel = [canceled(1, 1), said(1, Canceled, 2)];
        assert_eq!(
            MergeRequests::admit(&of_cancel, &[]).map(|of| of.len()),
            Ok(2)
        );

        // A status of a request that nobody made refuses the whole batch.
        let refused = MergeRequests::admit(&[requested(1, FIRST, 1), said(9, Queued, 2)], &[])
            .expect_err("refused");
        assert!(
            refused.contains(LAUNCH) && refused.contains('9'),
            "{refused}"
        );
    }
}
