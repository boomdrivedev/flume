//! One read of the parts of a status while it goes on: what it asks another
//! tool about, place by place, and the places that it passes over.
//!
//! A tool can take a call and stay silent. So flume host waits for no place's
//! read past a bound of its own: it gives the read up, and reads again with
//! that place passed over. Of a place passed over, a read gives what flume
//! holds of it as it stands, with the facts that were read of it last, and asks
//! no tool for others. The read given up runs on by itself, since nothing ends
//! a call that waits, and it begins no other place's facts. What it then reads
//! of the place is kept here, for whoever gave it up to take
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
//! a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).

use crate::parts::PlacePart;
use crate::status::{merge_queue_by, OwnFacts};
use flume_seams::Seconds;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// One read of parts under way. A clone is the same read: the call that makes
/// it holds one while it runs.
#[derive(Clone)]
pub struct UnderWay(Arc<Going>);

struct Going {
    /// The places, by their ids, that the read passes over.
    but: BTreeSet<String>,
    /// Each place as it was read last, by its id.
    last: BTreeMap<String, Arc<PlacePart>>,
    /// When the merge queue's answers are waited for no longer.
    until: Instant,
    went: Mutex<Went>,
}

#[derive(Default)]
struct Went {
    /// The places whose facts the read asks other tools for, by their ids.
    places: BTreeMap<String, Asked>,
    given_up: bool,
}

struct Asked {
    /// Whether the claim store is asked about the place.
    claims: bool,
    stands: Stands,
}

enum Stands {
    ToBegin,
    Asks,
    /// Its facts, once a read that was given up has them.
    Ended(Option<Arc<PlacePart>>),
}

/// What a place's facts are read from.
#[derive(Clone, Copy)]
pub(crate) enum FactsFrom<'a> {
    /// Each tool that holds them.
    Tools,
    /// The last read of them and when it was, none where none was, since a
    /// tool has not answered.
    Last(Option<(&'a OwnFacts, Seconds)>),
    /// Each tool but the claim store, for an answer that waits for none of it.
    NoClaims,
}

impl UnderWay {
    /// A read that begins now, after `last` was read, and passes over the
    /// places `but`. One that follows `before`, which was given up, waits for
    /// the merge queue no longer than that one did.
    pub fn new(
        last: BTreeMap<String, Arc<PlacePart>>,
        but: BTreeSet<String>,
        before: Option<&UnderWay>,
    ) -> UnderWay {
        UnderWay(Arc::new(Going {
            but,
            last,
            until: before.map_or_else(merge_queue_by, |before| before.0.until),
            went: Mutex::default(),
        }))
    }

    /// A read that passes over no place.
    pub fn whole() -> UnderWay {
        UnderWay::new(BTreeMap::new(), BTreeSet::new(), None)
    }

    /// The places whose facts the read waits for a tool for now, by their ids.
    pub fn asking(&self) -> BTreeSet<String> {
        let went = crate::lock(&self.0.went);
        let asks = |of: &&Asked| matches!(of.stands, Stands::Asks);
        let places = went.places.iter().filter(|(_, of)| asks(of));
        places.map(|(id, _)| id.clone()).collect()
    }

    /// The places `long`, which the read has waited too long for, with each
    /// that would wait for the same claim store.
    pub fn late(&self, long: BTreeSet<String>) -> BTreeSet<String> {
        let went = crate::lock(&self.0.went);
        let claims = |id: &String| went.places.get(id).is_some_and(|of| of.claims);
        if !long.iter().any(claims) {
            return long;
        }
        let waits = went.places.iter().filter(|(_, of)| {
            let ended = matches!(of.stands, Stands::Ended(_));
            of.claims && !ended
        });
        let waits: Vec<String> = waits.map(|(id, _)| id.clone()).collect();
        long.into_iter().chain(waits).collect()
    }

    /// Nobody waits for the read any more: it begins no other place's facts.
    pub fn give_up(&self) {
        crate::lock(&self.0.went).given_up = true;
    }

    /// Whether the call that made the read ended: no clone but this one stands.
    pub fn over(&self) -> bool {
        Arc::strong_count(&self.0) == 1
    }

    /// Whether a read that was given up has what it can give of the place `id`.
    /// One that it never began waits as long as the read does, since the same
    /// tool would hold it.
    pub fn ended(&self, id: &str) -> bool {
        let read = {
            let went = crate::lock(&self.0.went);
            let of = went.places.get(id);
            of.is_some_and(|of| matches!(of.stands, Stands::Ended(_)))
        };
        read || self.over()
    }

    /// The part of the place `id` that a read given up read all the same.
    pub fn read_after_all(&self, id: &str) -> Option<Arc<PlacePart>> {
        match &crate::lock(&self.0.went).places.get(id)?.stands {
            Stands::Ended(part) => part.clone(),
            Stands::ToBegin | Stands::Asks => None,
        }
    }

    pub(crate) fn until(&self) -> Instant {
        self.0.until
    }

    pub(crate) fn passes(&self, id: &str) -> bool {
        self.0.but.contains(id)
    }

    /// The place `id` as it was read last.
    pub(crate) fn last(&self, id: &str) -> Option<&Arc<PlacePart>> {
        self.0.last.get(id)
    }

    /// The read is to ask for the facts of `places`, each with whether the
    /// claim store is asked about it.
    pub(crate) fn to_ask(&self, places: impl Iterator<Item = (String, bool)>) {
        let stands = |claims| Asked {
            claims,
            stands: Stands::ToBegin,
        };
        let places = places.map(|(id, claims)| (id, stands(claims)));
        crate::lock(&self.0.went).places.extend(places);
    }

    /// The read of the place `id` begins; false where the read was given up.
    pub(crate) fn begins(&self, id: &str) -> bool {
        let mut went = crate::lock(&self.0.went);
        if went.given_up {
            return false;
        }
        if let Some(of) = went.places.get_mut(id) {
            of.stands = Stands::Asks;
        }
        true
    }

    /// The read of the place `id` ended, and `part` makes its part, which is
    /// kept only where the read was given up.
    pub(crate) fn ends(&self, id: &str, part: impl FnOnce() -> PlacePart) {
        let mut went = crate::lock(&self.0.went);
        let kept = went.given_up.then(|| Arc::new(part()));
        if let Some(of) = went.places.get_mut(id) {
            of.stands = Stands::Ended(kept);
        }
    }
}
