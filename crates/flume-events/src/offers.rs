//! What flume's store gives of each launch that planning offers: the fold
//! of `v1.LaunchOffered`, `v7.LaunchOffered`, `v9.LaunchOffered`,
//! `v10.LaunchOffered`, `v1.LeaseTaken`, `v5.LaunchDeclined` and
//! `v10.LaunchDeclined`, in the order the store gives them, into one
//! [`OfferFacts`] for each launch
//! (a-launch-is-offered-only-to-hosts-that-can-take-it,
//! one-host-at-a-time-holds-a-launchs-numbered-lease,
//! planning-renews-a-taken-lease-while-its-host-is-alive). The drive store
//! gives the events in its settled order, so the first take of a lease that
//! the fold gives is the first that every host of the drive reads.

use crate::{v1, v10, v7, v9, Event};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The id that a test gives the unit or the bolt it calls `name`, in the form
/// that `v9.LaunchOffered` holds a planned work's id to: `name`'s bytes in
/// hexadecimal, and zeros up to 32 digits. Two names give two ids.
///
/// # Panics
///
/// Where `name` is longer than 16 bytes.
pub fn made_up_work_id(name: &str) -> String {
    assert!(name.len() <= 16, "a longer name than an id holds: {name}");
    let digits: String = name.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("{digits:0<32}")
}

/// The unit or the bolt of the drive's plan that a launch runs, as
/// `v9.LaunchOffered` and `v10.LaunchOffered` give it: its type, `unit` or `bolt`, and its id in
/// Rollway's store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedWorkFacts {
    #[serde(rename = "type")]
    pub type_: String,
    pub id: String,
}

/// The saved commit that an offer names to go on from, as
/// `v9.LaunchOffered` and `v10.LaunchOffered` give it: the commit, and the launch and the lease's
/// number that it was saved under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFacts {
    pub head: String,
    pub launch: String,
    pub lease: i64,
}

/// A launch as planning's newest offer gives it, `v1.LaunchOffered`'s,
/// `v7.LaunchOffered`'s, `v9.LaunchOffered`'s or `v10.LaunchOffered`'s facts: the lease's number and expiry, the repository's `owner/name`, the
/// kind's identity, the place's name, the brief, the base, the stream, the
/// priority, the intent and whether its submission is held; and the
/// parameters, byte for byte, which version 1 cannot give and flume never
/// reads (a-launch-carries-parameters-that-flume-never-reads). Versions 9
/// and 10 alone give the planned work and the saved commit, and have no hold,
/// and version 10 alone gives the elaboration that the launch runs, by its id
/// in Rollway's store, and the one computer that may take it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferedFacts {
    pub lease: i64,
    pub expires_at: String,
    pub repository: String,
    pub kind: String,
    pub name: String,
    pub brief: String,
    pub base: Option<String>,
    pub stream: Option<String>,
    pub priority: i64,
    pub intent: Option<String>,
    pub hold_submission: bool,
    pub parameters: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_work: Option<PlannedWorkFacts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved: Option<SavedFacts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elaboration: Option<String>,
    /// The one computer that may take the launch, by its id. None where any
    /// computer that can may take it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
}

impl From<&v1::LaunchOffered> for OfferedFacts {
    fn from(offered: &v1::LaunchOffered) -> OfferedFacts {
        OfferedFacts {
            lease: offered.lease,
            expires_at: offered.expires_at.0.clone(),
            repository: offered.repository.clone(),
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            brief: offered.brief.clone(),
            base: offered.base.clone(),
            stream: offered.stream.clone(),
            priority: offered.priority,
            intent: offered.intent.clone(),
            hold_submission: offered.hold_submission,
            parameters: None,
            planned_work: None,
            saved: None,
            elaboration: None,
            host: None,
        }
    }
}

impl From<&v7::LaunchOffered> for OfferedFacts {
    fn from(offered: &v7::LaunchOffered) -> OfferedFacts {
        OfferedFacts {
            lease: offered.lease,
            expires_at: offered.expires_at.0.clone(),
            repository: offered.repository.clone(),
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            brief: offered.brief.clone(),
            base: offered.base.clone(),
            stream: offered.stream.clone(),
            priority: offered.priority,
            intent: offered.intent.clone(),
            hold_submission: offered.hold_submission,
            parameters: offered.parameters.clone(),
            planned_work: None,
            saved: None,
            elaboration: None,
            host: None,
        }
    }
}

impl From<&v9::LaunchOffered> for OfferedFacts {
    fn from(offered: &v9::LaunchOffered) -> OfferedFacts {
        OfferedFacts {
            lease: offered.lease,
            expires_at: offered.expires_at.0.clone(),
            repository: offered.repository.clone(),
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            brief: offered.brief.clone(),
            base: offered.base.clone(),
            stream: offered.stream.clone(),
            priority: offered.priority,
            intent: offered.intent.clone(),
            hold_submission: false,
            parameters: offered.parameters.clone(),
            planned_work: offered.planned_work.as_ref().map(|work| PlannedWorkFacts {
                type_: word(&work.type_),
                id: work.id.clone(),
            }),
            saved: offered.saved.as_ref().map(|saved| SavedFacts {
                head: saved.head.0.clone(),
                launch: saved.launch.0.clone(),
                lease: saved.lease,
            }),
            elaboration: None,
            host: None,
        }
    }
}

impl From<&v10::LaunchOffered> for OfferedFacts {
    fn from(offered: &v10::LaunchOffered) -> OfferedFacts {
        OfferedFacts {
            lease: *offered.lease_number,
            expires_at: offered.expires_at.0.clone(),
            repository: offered.repository.clone(),
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            brief: offered.brief.clone(),
            base: offered.base.clone(),
            stream: offered.stream.clone(),
            priority: offered.priority,
            intent: offered.intent.clone(),
            hold_submission: false,
            parameters: offered.parameters.clone(),
            planned_work: offered.planned_work.as_ref().map(|work| PlannedWorkFacts {
                type_: word(&work.work_type),
                id: work.work_id.to_string(),
            }),
            saved: offered.saved.as_ref().map(|saved| SavedFacts {
                head: saved.head.0.clone(),
                launch: saved.launch_id.0.clone(),
                lease: *saved.lease_number,
            }),
            elaboration: offered.elaboration.clone(),
            host: offered.host.clone(),
        }
    }
}

/// The name alone of the kind `kind`, which can be a whole identity,
/// `<source>/<name>@<version>`.
fn kind_name(kind: &str) -> &str {
    let named = kind.rsplit('/').next().unwrap_or(kind);
    named.split('@').next().unwrap_or(named)
}

/// A host's take of a lease, as `v1.LeaseTaken` gives it: the place it
/// takes the lease for, the host where its `host.toml` names one, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeFacts {
    pub place: String,
    pub host: Option<String>,
    pub at: String,
}

/// A host's decline of a lease, as `v5.LaunchDeclined` and
/// `v10.LaunchDeclined` give it: the host, the first thing in the way,
/// flume's words for it, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclineFacts {
    pub host: String,
    /// `repository`, `kind`, `stream`, `blocked` or `room`; version 5 calls
    /// it the lack, and has no `blocked`.
    pub reason: String,
    pub words: String,
    pub at: String,
}

/// One numbered lease of a launch: the newest expiry offered at its number,
/// none where no offer names the number, each take of it in the store's
/// order, and each decline of it in the store's order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberFacts {
    pub number: i64,
    pub expires_at: Option<String>,
    pub takes: Vec<TakeFacts>,
    pub declines: Vec<DeclineFacts>,
}

impl NumberFacts {
    fn new(number: i64) -> NumberFacts {
        NumberFacts {
            number,
            expires_at: None,
            takes: vec![],
            declines: vec![],
        }
    }

    /// The first take of the lease in the store's order, which holds it
    /// (one-host-at-a-time-holds-a-launchs-numbered-lease).
    pub fn first_take(&self) -> Option<&TakeFacts> {
        self.takes.first()
    }

    /// Each decline of the lease by `host`, in the store's order.
    pub fn declines_by<'a>(&'a self, host: &'a str) -> impl Iterator<Item = &'a DeclineFacts> {
        self.declines
            .iter()
            .filter(move |decline| decline.host == host)
    }
}

/// What flume's store gives of one launch that planning offers: its id, its
/// newest offer's facts, its newest lease's number, and each numbered lease
/// that an offer, a take or a decline names, in order of number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferFacts {
    pub launch: String,
    pub offer: OfferedFacts,
    /// The greatest number that planning offered the launch at: planning
    /// offers a launch again at the next number once its lease lapses.
    pub lease: i64,
    pub leases: Vec<NumberFacts>,
}

impl OfferFacts {
    /// Whether this launch and `other` are tries of one planned work, in one
    /// repository and under one kind and name, so that the later one goes on
    /// from the branch that the earlier one left. An offer that names no
    /// planned work is another try of none
    /// (a-unit-that-came-back-is-tried-again-or-dropped).
    pub fn tries_the_work_of(&self, other: &OfferFacts) -> bool {
        let (ours, theirs) = (&self.offer, &other.offer);
        self.launch != other.launch
            && ours.planned_work.is_some()
            && ours.planned_work == theirs.planned_work
            && ours.repository == theirs.repository
            && ours.name == theirs.name
            && kind_name(&ours.kind) == kind_name(&theirs.kind)
    }

    /// The lease numbered `number`, when an event names it.
    pub fn number(&self, number: i64) -> Option<&NumberFacts> {
        self.leases.iter().find(|held| held.number == number)
    }

    /// The launch's newest lease, the one its newest offer names.
    pub fn newest(&self) -> Option<&NumberFacts> {
        self.number(self.lease)
    }

    /// The newest expiry offered at `number`, which each renewal moves.
    pub fn expires_at(&self, number: i64) -> Option<&str> {
        self.number(number)?.expires_at.as_deref()
    }
}

/// An offer, a take or a decline that the store holds and that does not read,
/// as one that its version's schema refuses: its name, what of its launch, its
/// lease's number and its expiry can still be told, and why it does not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadFacts {
    pub name: String,
    pub launch: Option<String>,
    pub lease: Option<i64>,
    pub expires_at: Option<String>,
    pub why: String,
}

impl UnreadFacts {
    /// The event `name` with the arguments `args`, which does not read for
    /// `why`.
    pub fn of(name: &str, args: &Value, why: &str) -> UnreadFacts {
        let text = |field: &str| args[field].as_str().map(str::to_string);
        // Version 10 gives the launch and the lease's number names of its own.
        let number = args["lease_number"].as_i64();
        UnreadFacts {
            name: name.to_string(),
            launch: text("launch_id").or_else(|| text("launch")),
            lease: number.or_else(|| args["lease"].as_i64()),
            expires_at: text("expires_at"),
            why: why.to_string(),
        }
    }

    /// Whether it is an offer.
    pub fn is_offer(&self) -> bool {
        self.name.ends_with(".LaunchOffered")
    }

    /// Whether it can offer `launch` at a newer lease than `number`.
    pub fn offers_past(&self, launch: &str, number: i64) -> bool {
        let newer = self.lease.is_none_or(|lease| lease > number);
        self.is_offer() && newer && self.launch.as_deref() == Some(launch)
    }

    /// Whether nothing can be taken or launched from `offer` beside it: it can
    /// be an offer at a newer lease, or another host's take of the same one.
    pub fn holds_back(&self, offer: &OfferFacts) -> bool {
        let takes = self.name == crate::name_of::<v1::LeaseTaken>()
            && self.launch.as_deref() == Some(offer.launch.as_str())
            && self.lease.is_none_or(|lease| lease == offer.lease);
        takes || self.offers_past(&offer.launch, offer.lease)
    }
}

/// The offers that a list of events makes, one for each launch, in the
/// order each launch was first offered. A take or a decline folds in
/// whatever its order against its launch's offer, and a launch that no
/// offer names is given nowhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    launches: Vec<String>,
    offered: std::collections::BTreeMap<String, Unoffered>,
    /// Those that do not read, and that no later offer stands in for.
    unread: Vec<UnreadFacts>,
}

/// A launch's facts as the fold holds them before an offer names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Unoffered {
    offer: Option<OfferedFacts>,
    lease: i64,
    leases: Vec<NumberFacts>,
}

impl Offers {
    /// The offers that `events` make, applied in order.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> Offers {
        let mut offers = Offers::default();
        for event in events {
            offers.apply(event);
        }
        offers
    }

    /// The fold of one event:
    ///
    /// - `v1.LaunchOffered`, `v7.LaunchOffered`, `v9.LaunchOffered` or
    ///   `v10.LaunchOffered`, one launch's offers in each form alike, makes its number's lease where none is held,
    ///   sets the number's expiry to its own, and where its number is at
    ///   least the launch's newest, makes it the newest and its facts the
    ///   offer's.
    /// - `v1.LeaseTaken` pushes its take to its number's takes.
    /// - `v5.LaunchDeclined` or `v10.LaunchDeclined` pushes its decline to
    ///   its number's declines.
    ///
    /// Every other event changes nothing.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::LaunchOffered(offered) => self.offer(&offered.launch, offered.into()),
            Event::V7LaunchOffered(offered) => self.offer(&offered.launch, offered.into()),
            Event::V9LaunchOffered(offered) => self.offer(&offered.launch, offered.into()),
            Event::V10LaunchOffered(offered) => self.offer(&offered.launch_id, offered.into()),
            Event::LeaseTaken(taken) => {
                let launch = self.launch_mut(&taken.launch);
                number_mut(&mut launch.leases, taken.lease)
                    .takes
                    .push(TakeFacts {
                        place: taken.place.0.clone(),
                        host: taken.host.clone(),
                        at: taken.at.0.clone(),
                    });
            }
            Event::LaunchDeclined(declined) => self.decline(
                &declined.launch,
                declined.lease,
                DeclineFacts {
                    host: declined.host.clone(),
                    reason: word(&declined.lack),
                    words: declined.words.clone(),
                    at: declined.at.0.clone(),
                },
            ),
            Event::V10LaunchDeclined(declined) => self.decline(
                &declined.launch_id,
                *declined.lease_number,
                DeclineFacts {
                    host: declined.host.clone(),
                    reason: word(&declined.reason),
                    words: declined.words.clone(),
                    at: declined.at.0.clone(),
                },
            ),
            _ => {}
        }
    }

    /// The fold of an event that does not read. It changes no launch, so each
    /// other event counts as it did, and it is given by [`Offers::unread`]
    /// until a later offer of its launch stands in for it. Of a renewal
    /// written again and again, the newest is given.
    pub fn pass_over(&mut self, unread: UnreadFacts) {
        self.unread.retain(|of| {
            (&of.name, &of.launch, of.lease) != (&unread.name, &unread.launch, unread.lease)
        });
        self.unread.push(unread);
    }

    /// Each event that did not read, in order, and that no later offer of its
    /// launch stands in for: one at a newer lease, or for an offer, one at its
    /// own lease.
    pub fn unread(&self) -> &[UnreadFacts] {
        &self.unread
    }

    /// The fold of one decline of the lease `number` of `launch`, whatever its
    /// version.
    fn decline(&mut self, launch: &str, number: i64, facts: DeclineFacts) {
        number_mut(&mut self.launch_mut(launch).leases, number)
            .declines
            .push(facts);
    }

    /// The fold of one offer of `launch`, whatever its version.
    fn offer(&mut self, launch: &str, facts: OfferedFacts) {
        self.unread.retain(|of| {
            let over = of
                .lease
                .is_none_or(|lease| lease < facts.lease || (of.is_offer() && lease == facts.lease));
            !(over && of.launch.as_deref() == Some(launch))
        });
        let launch = self.launch_mut(launch);
        number_mut(&mut launch.leases, facts.lease).expires_at = Some(facts.expires_at.clone());
        if facts.lease >= launch.lease {
            launch.lease = facts.lease;
            launch.offer = Some(facts);
        }
    }

    /// The guard against a repeated take or decline, over the offers that
    /// the store's copy holds, its own unsettled events among them: `events`
    /// but each `v1.LeaseTaken` of a lease that the copy, or the batch
    /// before it, holds a take of by the same host, and each
    /// `v10.LaunchDeclined` of a lease that the copy holds a take of by the
    /// same host, or that the host declined before for the same thing: for the
    /// same reason, and for `kind`, `stream` and `blocked`, each of which holds
    /// more than one thing, in the same words. Whether other words of those
    /// name another thing is for who declines to say
    /// (every-act-of-flume-is-safe-to-repeat,
    /// a-host-declines-an-offer-once-for-each-lack-it-names). Every other
    /// event passes.
    pub fn admit(&self, events: &[Event]) -> Vec<Event> {
        let mut working = self.clone();
        let mut taken = vec![];
        for event in events {
            let again = match event {
                Event::LeaseTaken(take) => working
                    .held(&take.launch, take.lease)
                    .is_some_and(|held| held.takes.iter().any(|by| by.host == take.host)),
                Event::V10LaunchDeclined(decline) => working
                    .held(&decline.launch_id, *decline.lease_number)
                    .is_some_and(|held| {
                        let reason = word(&decline.reason);
                        let of_many = matches!(reason.as_str(), "kind" | "stream" | "blocked");
                        held.takes
                            .iter()
                            .any(|by| by.host.as_deref() == Some(decline.host.as_str()))
                            || held.declines_by(&decline.host).any(|before| {
                                before.reason == reason
                                    && (!of_many || before.words == decline.words)
                            })
                    }),
                _ => false,
            };
            if again {
                continue;
            }
            working.apply(event);
            taken.push(event.clone());
        }
        taken
    }

    /// The lease `number` of `launch`, where an event names it.
    fn held(&self, launch: &str, number: i64) -> Option<&NumberFacts> {
        self.offered
            .get(launch)?
            .leases
            .iter()
            .find(|held| held.number == number)
    }

    fn launch_mut(&mut self, launch: &str) -> &mut Unoffered {
        if !self.offered.contains_key(launch) {
            self.launches.push(launch.to_string());
        }
        self.offered.entry(launch.to_string()).or_default()
    }

    /// Each launch that an offer names, in the order each was first named.
    pub fn offers(&self) -> Vec<OfferFacts> {
        self.launches
            .iter()
            .filter_map(|launch| {
                let held = self.offered.get(launch)?;
                Some(OfferFacts {
                    launch: launch.clone(),
                    offer: held.offer.clone()?,
                    lease: held.lease,
                    leases: held.leases.clone(),
                })
            })
            .collect()
    }
}

fn number_mut(leases: &mut Vec<NumberFacts>, number: i64) -> &mut NumberFacts {
    let at = match leases.binary_search_by(|held| held.number.cmp(&number)) {
        Ok(at) => at,
        Err(at) => {
            leases.insert(at, NumberFacts::new(number));
            at
        }
    };
    &mut leases[at]
}

/// The word that a generated text value writes as.
fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        other => panic!("a word of the schema writes as text, not {other:?}"),
    }
}

/// `v1.LeaseTaken` of the lease `number` of `launch`, for the place
/// `place`, by `host`, at `at`.
pub fn lease_taken_event(
    launch: &str,
    number: i64,
    place: &str,
    host: Option<&str>,
    at: &str,
) -> Event {
    let taken: v1::LeaseTaken = serde_json::from_value(json!({
        "launch": launch,
        "lease": number,
        "place": place,
        "host": host,
        "at": at,
    }))
    .expect("a take's facts make a LeaseTaken");
    Event::LeaseTaken(taken)
}

/// `v10.LaunchDeclined` of the lease `number` of `launch`, by `host`, for
/// `reason`, with `words`, at `at`. The words are cut to the thousand
/// characters the schema holds.
pub fn launch_declined_event(
    launch: &str,
    number: i64,
    host: &str,
    reason: &str,
    words: &str,
    at: &str,
) -> Event {
    let words: String = words.chars().take(1000).collect();
    let declined: v10::LaunchDeclined = serde_json::from_value(json!({
        "launch_id": launch,
        "lease_number": number,
        "host": host,
        "reason": reason,
        "words": words,
        "at": at,
    }))
    .expect("a decline's facts make a LaunchDeclined");
    Event::V10LaunchDeclined(declined)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(launch: &str, lease: i64, expires_at: &str, name: &str) -> Event {
        Event::read(
            "v1.LaunchOffered",
            json!({
                "launch": launch,
                "lease": lease,
                "expires_at": expires_at,
                "repository": "acme/atlas",
                "kind": "flume/fix@2",
                "name": name,
                "brief": "Give each drive its store.",
                "base": "main",
                "stream": null,
                "priority": 0,
                "intent": null,
                "hold_submission": false,
            }),
        )
        .expect("an offer")
    }

    /// launch-offers' fold: each launch's newest offer's facts, its newest
    /// lease's number, the newest expiry offered at each number, each
    /// number's takes in order and each number's declines, in the order
    /// given (a-launch-is-offered-only-to-hosts-that-can-take-it,
    /// one-host-at-a-time-holds-a-launchs-numbered-lease).
    #[test]
    fn offers_fold_into_each_launchs_newest_lease_takes_and_declines() {
        let place_b = "4bf92f3577b34da6a3ce929d0e0e4736";
        let place_a = "00f067aa0ba902b7a3ce929d0e0e4736";
        let events = [
            offered("one", 1, "2026-12-11T10:00:00Z", "first"),
            offered("two", 1, "2026-12-11T10:05:00Z", "other"),
            offered("one", 1, "2026-12-11T10:15:00Z", "first"),
            lease_taken_event("one", 1, place_b, Some("b"), "2026-12-11T09:31:00Z"),
            lease_taken_event("one", 1, place_a, Some("a"), "2026-12-11T09:30:00Z"),
            offered("one", 2, "2026-12-11T11:00:00Z", "second"),
            launch_declined_event(
                "one",
                2,
                "a",
                "room",
                "a stage waits for room",
                "2026-12-11T10:31:00Z",
            ),
            launch_declined_event(
                "one",
                2,
                "a",
                "stream",
                "no stream work",
                "2026-12-11T10:32:00Z",
            ),
            // A take of a launch no offer names is given nowhere.
            lease_taken_event("three", 1, place_a, None, "2026-12-11T09:30:00Z"),
        ];
        let offers = Offers::of(&events).offers();
        let launches: Vec<&str> = offers.iter().map(|held| held.launch.as_str()).collect();
        assert_eq!(launches, ["one", "two"]);

        let one = &offers[0];
        assert_eq!(one.lease, 2);
        assert_eq!(one.offer.lease, 2);
        assert_eq!(one.offer.name, "second");
        assert_eq!(one.offer.expires_at, "2026-12-11T11:00:00Z");
        assert_eq!(one.expires_at(1), Some("2026-12-11T10:15:00Z"));
        assert_eq!(one.expires_at(2), Some("2026-12-11T11:00:00Z"));

        let first = one.number(1).expect("lease 1");
        let hosts: Vec<Option<&str>> = first
            .takes
            .iter()
            .map(|take| take.host.as_deref())
            .collect();
        assert_eq!(hosts, [Some("b"), Some("a")]);
        assert_eq!(
            first.first_take().map(|take| take.place.as_str()),
            Some(place_b)
        );
        assert!(first.declines.is_empty());

        let second = one.newest().expect("lease 2");
        assert_eq!(second.number, 2);
        assert!(second.takes.is_empty());
        let declines: Vec<(&str, &str)> = second
            .declines_by("a")
            .map(|decline| (decline.reason.as_str(), decline.words.as_str()))
            .collect();
        assert_eq!(
            declines,
            [
                ("room", "a stage waits for room"),
                ("stream", "no stream work")
            ]
        );
        assert_eq!(second.declines_by("b").count(), 0);

        let two = &offers[1];
        assert_eq!(two.lease, 1);
        assert_eq!(two.offer.name, "other");
        assert_eq!(two.number(1).map(|held| held.takes.len()), Some(0));

        // An offer at an older number, given after the newer, moves its
        // own number's expiry and leaves the newest as it was.
        let mut late = events.to_vec();
        late.push(offered("one", 1, "2026-12-11T10:45:00Z", "first"));
        let offers = Offers::of(&late).offers();
        assert_eq!(offers[0].lease, 2);
        assert_eq!(offers[0].offer.name, "second");
        assert_eq!(offers[0].expires_at(1), Some("2026-12-11T10:45:00Z"));
    }

    /// launch-offers' "Two forms of one launch's offers": offers of versions
    /// 1 and 7 of one launch are one launch, whose newest lease counts, with
    /// the parameters that its offer gives, byte for byte, and none where
    /// it gives null or is of version 1
    /// (a-launch-carries-parameters-that-flume-never-reads).
    #[test]
    fn offers_of_two_versions_are_one_launch() {
        let text = "{\"unit\": \"it's \\\"one\\\"\"}\r\n{{brief}} $HOME\n\n";
        let seventh = |lease: i64, parameters: serde_json::Value| {
            let first = offered("one", lease, "2026-12-11T10:00:00Z", "first");
            let mut args = first.args();
            args["parameters"] = parameters;
            Event::read("v7.LaunchOffered", args).expect("an offer of version 7")
        };
        let first = |lease| offered("one", lease, "2026-12-11T10:30:00Z", "first");
        let newest = |events: &[Event]| {
            let offers = Offers::of(events).offers();
            assert_eq!(offers.len(), 1, "{offers:?}");
            (offers[0].lease, offers[0].offer.parameters.clone())
        };
        let given = Some(text.to_string());
        assert_eq!(newest(&[seventh(1, json!(text))]), (1, given.clone()));
        assert_eq!(newest(&[seventh(1, json!(null))]), (1, None));
        assert_eq!(
            newest(&[first(1), seventh(2, json!(text))]),
            (2, given.clone())
        );
        assert_eq!(newest(&[seventh(2, json!(text)), first(1)]), (2, given));
        assert_eq!(newest(&[seventh(1, json!(text)), first(2)]), (2, None));
    }

    /// launch-offers' "An offer of version 9": it folds as the other two
    /// forms do, with its parameters, its planned work and its saved commit,
    /// and with no hold; and two launches are tries of one work only where
    /// both name it, in one repository and under one kind and name.
    #[test]
    fn an_offer_of_version_9_names_its_work_and_its_saved_commit() {
        let ninth = |launch: &str, lease: i64, work: Option<&str>, kind: &str, name: &str| {
            let mut args = offered(launch, lease, "2026-12-11T11:00:00Z", name).args();
            let fields = args.as_object_mut().expect("an object");
            fields.remove("hold_submission");
            args["kind"] = kind.into();
            args["parameters"] = json!("{}");
            if let Some(work) = work {
                args["planned_work"] = json!({"type": "unit", "id": made_up_work_id(work)});
            }
            args["saved"] = json!({
                "head": "5598233e9f0c2b3a5598233e9f0c2b3a5598233e",
                "launch": "one",
                "lease": 1,
                "stage": "code",
            });
            Event::read("v9.LaunchOffered", args).expect("an offer of version 9")
        };
        let of = |event: Event| Offers::of(&[event]).offers().remove(0);
        let first = offered("one", 1, "2026-12-11T10:00:00Z", "first");
        let offers =
            Offers::of(&[first, ninth("one", 2, Some("u-1"), "flume/fix@2", "first")]).offers();
        assert_eq!(offers.len(), 1, "{offers:?}");
        let offer = &offers[0].offer;
        assert_eq!((offers[0].lease, offer.hold_submission), (2, false));
        assert_eq!(offer.parameters.as_deref(), Some("{}"));
        let work = offer.planned_work.as_ref().expect("its work");
        assert_eq!(
            (work.type_.as_str(), &work.id),
            ("unit", &made_up_work_id("u-1"))
        );
        let saved = offer.saved.as_ref().expect("its saved commit");
        assert_eq!((saved.launch.as_str(), saved.lease), ("one", 1));

        let again = |id, kind, name| of(ninth("two", 1, id, kind, name));
        let tries = |other: OfferFacts| other.tries_the_work_of(&offers[0]);
        assert!(tries(again(Some("u-1"), "flume/fix@3", "first")));
        assert!(!tries(again(Some("u-2"), "flume/fix@2", "first")));
        assert!(!tries(again(None, "flume/fix@2", "first")));
        assert!(!tries(again(Some("u-1"), "flume/chore@2", "first")));
        assert!(!tries(again(Some("u-1"), "flume/fix@2", "second")));
        assert!(!offers[0].tries_the_work_of(&offers[0]), "a try of itself");
    }

    /// launch-offers' "A renewal in a newer form": an offer in version 7, the
    /// host's take of it, and a second offer of the same launch at the same
    /// number in version 9 are one launch at one lease, which keeps its take,
    /// and has the renewal's expiry and its planned work.
    #[test]
    fn a_renewal_in_version_9_is_the_offer_that_version_7_made() {
        let first = offered("one", 1, "2026-12-11T10:00:00Z", "first");
        let mut args = first.args();
        args["parameters"] = json!("{}");
        let seventh = Event::read("v7.LaunchOffered", args.clone()).expect("version 7");
        args.as_object_mut()
            .expect("an object")
            .remove("hold_submission");
        args["expires_at"] = json!("2026-12-11T10:30:00Z");
        args["planned_work"] = json!({"type": "bolt", "id": made_up_work_id("b-1")});
        let ninth = Event::read("v9.LaunchOffered", args).expect("version 9");
        let place = "4bf92f3577b34da6a3ce929d0e0e4736";
        let take = lease_taken_event("one", 1, place, Some("a"), "2026-12-11T09:30:00Z");

        let copy = Offers::of(&[seventh, take.clone(), ninth]);
        let offers = copy.offers();
        assert_eq!(offers.len(), 1, "{offers:?}");
        assert_eq!((offers[0].lease, offers[0].leases.len()), (1, 1));
        assert_eq!(offers[0].expires_at(1), Some("2026-12-11T10:30:00Z"));
        let held = offers[0].newest().and_then(NumberFacts::first_take);
        assert_eq!(held.map(|take| take.place.as_str()), Some(place));
        let work = offers[0].offer.planned_work.as_ref().expect("its work");
        assert_eq!(
            (work.type_.as_str(), &work.id),
            ("bolt", &made_up_work_id("b-1"))
        );
        assert!(copy.admit(&[take]).is_empty(), "taken twice");
    }

    /// launch-offers' "An event that does not read": it changes no launch, it
    /// is given once however often it is written again, it holds back its own
    /// launch alone, and a later offer of its launch stands in for it.
    #[test]
    fn an_event_that_does_not_read_is_passed_over() {
        let at = "2026-12-11T10:00:00Z";
        let unread = |name: &str, lease: Value| {
            let args = json!({"launch": "one", "lease": lease, "expires_at": at});
            UnreadFacts::of(name, &args, "its schema refuses it")
        };
        let events = [
            offered("one", 1, at, "first"),
            offered("two", 1, at, "other"),
        ];
        let good = Offers::of(&events).offers();
        let passed = |of: &[UnreadFacts]| {
            let mut offers = Offers::of(&events);
            of.iter().cloned().for_each(|of| offers.pass_over(of));
            assert_eq!(offers.offers(), good, "{of:?}");
            offers
        };
        let held = |of: UnreadFacts| [0, 1].map(|at| of.holds_back(&good[at]));

        let newer = unread("v9.LaunchOffered", json!(2));
        assert_eq!(passed(&[newer.clone(), newer.clone()]).unread().len(), 1);
        assert_eq!(held(newer.clone()), [true, false]);
        assert_eq!(
            held(unread("v9.LaunchOffered", json!("two"))),
            [true, false]
        );
        assert_eq!(held(unread("v9.LaunchOffered", json!(1))), [false, false]);
        assert_eq!(held(unread("v1.LeaseTaken", json!(1))), [true, false]);
        assert_eq!(held(unread("v5.LaunchDeclined", json!(1))), [false, false]);

        let after = |of: UnreadFacts, lease: i64| {
            let mut offers = passed(&[of]);
            offers.apply(&offered("two", 9, at, "other"));
            assert_eq!(offers.unread().len(), 1, "another launch's offer");
            offers.apply(&offered("one", lease, at, "first"));
            offers.unread().len()
        };
        assert_eq!(after(newer.clone(), 1), 1, "an offer at an older lease");
        assert_eq!(after(newer, 2), 0, "an offer at its lease");
        assert_eq!(after(unread("v1.LeaseTaken", json!(1)), 1), 1, "a renewal");
        assert_eq!(
            after(unread("v1.LeaseTaken", json!(1)), 2),
            0,
            "a new lease"
        );
    }

    /// The guard against a repeated take or decline: a host's second take
    /// of a lease is not taken, nor a decline for the thing of an earlier one
    /// of its own, nor a decline of a lease it took; another thing, another
    /// host's take and another lease pass
    /// (every-act-of-flume-is-safe-to-repeat).
    #[test]
    fn a_repeated_take_or_decline_is_not_taken() {
        let place = "4bf92f3577b34da6a3ce929d0e0e4736";
        let other = "00f067aa0ba902b7a3ce929d0e0e4736";
        let at = "2026-12-11T09:30:00Z";
        let copy = Offers::of(&[
            offered("one", 1, "2026-12-11T10:00:00Z", "first"),
            lease_taken_event("one", 1, place, Some("a"), at),
            launch_declined_event("one", 2, "b", "room", "no room", at),
        ]);
        let batch = [
            lease_taken_event("one", 1, other, Some("a"), at),
            lease_taken_event("one", 1, other, Some("b"), at),
            lease_taken_event("one", 2, other, Some("c"), at),
            lease_taken_event("one", 2, place, Some("c"), at),
            launch_declined_event("one", 2, "b", "room", "still no room", at),
            launch_declined_event("one", 2, "b", "stream", "no stream", at),
            launch_declined_event("one", 1, "a", "room", "no room", at),
            launch_declined_event("one", 2, "b", "stream", "it runs no agent", at),
            launch_declined_event("one", 2, "b", "stream", "no stream", at),
        ];
        let taken = copy.admit(&batch);
        assert_eq!(taken, [1, 2, 5, 7].map(|at: usize| batch[at].clone()));
    }
}
