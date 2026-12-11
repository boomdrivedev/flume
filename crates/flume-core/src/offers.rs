//! What flume host does with each launch that the cloud's planning offers
//! in a drive's store (a-launch-is-offered-only-to-hosts-that-can-take-it,
//! flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room,
//! one-host-at-a-time-holds-a-launchs-numbered-lease). flume host reads
//! the drive's offers, takes and declines in the store's settled order,
//! and decides each open offer: an offer at its launch's newest lease,
//! whose newest expiry is after the host's clock and that no settled take
//! holds (an-expired-offer-is-neither-launched-nor-acted-on). It takes an
//! offer whose launch's own resolution finds nothing lacking, by
//! `v1.LeaseTaken` under a new place's id and the host's id, and declines
//! one it cannot take by `v5.LaunchDeclined`, naming the first thing it
//! lacks, once for each lack
//! (a-host-declines-an-offer-once-for-each-lack-it-names).

use crate::launch::{Lack, Lacking};
use crate::{Engine, RoomWanted};
use flume_seams::*;

/// What flume host made of one drive's offers at one decision: each take
/// it committed, by its launch, its lease's number and its place's id;
/// each decline it committed, by its launch, its lease's number and its
/// lack; and what it says in its log of each offer it left, by its launch
/// and its lease's number, with why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OffersDecided {
    pub taken: Vec<(String, i64, String)>,
    pub declined: Vec<(String, i64, Lack)>,
    pub left: Vec<(String, i64, String)>,
}

/// Whether the RFC 3339 time `at` is after `now`: an expiry flume cannot
/// read is none.
fn after(at: &str, now: Seconds) -> bool {
    rfc3339_read(at).is_some_and(|at| at > now)
}

impl Engine {
    /// Decides each open offer of flume's store of the drive `of`, as the
    /// host `host`, which the `host.toml` that the drive's store syncs
    /// through names. An offer is open where its lease is its launch's
    /// newest, the newest expiry offered at it is after the host's clock,
    /// and no settled take names it. Of each open offer, it makes the
    /// launch's own resolution with no write, and where that finds nothing
    /// lacking, takes the offer by `v1.LeaseTaken` with the launch, the
    /// lease's number, a new place's id, the host's id and the time; the
    /// store's guard takes no second take of a lease by the host
    /// (every-act-of-flume-is-safe-to-repeat). Where the resolution, or
    /// the stream's room, finds a lack, it declines the offer by
    /// `v5.LaunchDeclined` with the first lack and its words, where the
    /// store speaks version 5 and the host's newest decline of the lease
    /// names another lack or there is none; a store that does not speak
    /// version 5 is given no decline
    /// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
    /// It answers what it took, declined and left, or why the store's
    /// offers cannot be read.
    pub fn decide_offers(&self, of: &str, host: &str) -> Result<OffersDecided, String> {
        let drive = self.drives.store(of);
        let offers = drive
            .offers()
            .map_err(|why| format!("flume's store {} gives no offers: {why}", drive.id()))?;
        let now = self.host.now();
        let mut decided = OffersDecided::default();
        for offer in &offers {
            let number = offer.lease;
            let live = offer.expires_at(number).is_some_and(|at| after(at, now));
            let held = offer
                .newest()
                .is_some_and(|newest| !newest.takes.is_empty());
            if !live || held {
                continue;
            }
            match self.offer_resolves(of, offer) {
                Ok(()) => {
                    let place = self.new_id(32);
                    let take = lease_taken_event(
                        &offer.launch,
                        number,
                        &place,
                        Some(host),
                        &rfc3339_of(now),
                    );
                    match drive.commit(&[take]) {
                        Ok(0) => {}
                        Ok(_) => {
                            self.log(&format!(
                                "took lease {number} of the launch {} as the place {place}",
                                offer.launch
                            ));
                            decided.taken.push((offer.launch.clone(), number, place));
                        }
                        Err(why) => decided.left.push((
                            offer.launch.clone(),
                            number,
                            format!("flume's store {} refused the take: {why}", drive.id()),
                        )),
                    }
                }
                Err(lacking) => {
                    let again = offer
                        .newest()
                        .and_then(|newest| newest.newest_decline_by(host))
                        .is_some_and(|newest| newest.lack == lacking.lack.word());
                    if again || !drive.speaks(DECLINES) {
                        decided
                            .left
                            .push((offer.launch.clone(), number, lacking.words));
                        continue;
                    }
                    let decline = launch_declined_event(
                        &offer.launch,
                        number,
                        host,
                        lacking.lack.word(),
                        &lacking.words,
                        &rfc3339_of(now),
                    );
                    match drive.commit(&[decline]) {
                        Ok(0) => {}
                        Ok(_) => {
                            self.log(&format!(
                                "declined lease {number} of the launch {}, lacking its {}: {}",
                                offer.launch,
                                lacking.lack.word(),
                                lacking.words
                            ));
                            decided
                                .declined
                                .push((offer.launch.clone(), number, lacking.lack));
                        }
                        Err(why) => decided.left.push((
                            offer.launch.clone(),
                            number,
                            format!("flume's store {} refused the decline: {why}", drive.id()),
                        )),
                    }
                }
            }
        }
        Ok(decided)
    }

    /// The launch that `offer` gives in the drive `of`: in the host's one
    /// clone of its repository, by its address, on its base or the
    /// clone's default branch, with its kind, name, brief, stream,
    /// priority, intent and held submission, and no recipient
    /// (flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
    /// No clone there, or no base the clone gives, is the lack
    /// `repository`.
    pub(crate) fn offered_launch(&self, of: &str, offer: &OfferFacts) -> Result<Launch, Lacking> {
        let offered = &offer.offer;
        let folder = self.host.clone_of(&offered.repository).ok_or_else(|| {
            Lack::Repository.of(format!(
                "this host keeps no clone of {} under the root of its clones",
                offered.repository
            ))
        })?;
        let base = match &offered.base {
            Some(base) => base.clone(),
            None => self.history.default_branch(&folder).ok_or_else(|| {
                Lack::Repository.of(format!(
                    "the clone of {} at {folder} names no default branch, and the offer names no base",
                    offered.repository
                ))
            })?,
        };
        Ok(Launch {
            repository: folder,
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            base,
            brief: (!offered.brief.is_empty()).then(|| offered.brief.clone()),
            hold_submission: offered.hold_submission,
            priority: offered.priority,
            stream: offered.stream.clone(),
            intent: offered.intent.clone(),
            drive: Some(of.to_string()),
            ..Launch::default()
        })
    }

    /// The launch's own resolution of `offer` in the drive `of`, with no
    /// write, and its stream's room: nothing, or the first thing the host
    /// lacks to run it, in the order repository, kind, stream, room
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    fn offer_resolves(&self, of: &str, offer: &OfferFacts) -> Result<(), Lacking> {
        let launch = self.offered_launch(of, offer)?;
        let resolution = self.resolve_launch(&launch, None, None, None, None, true)?;
        match self.room_lacking(&resolution.held.place) {
            Some(lacking) => Err(lacking),
            None => Ok(()),
        }
    }

    /// Why a stage of `place` would wait for room in its stream now, as a
    /// stage's start counts it: a stage already waits for room there, or
    /// the agents running on the host and in the stream are not under the
    /// host's bound and the stream's, less what its other labels hold
    /// reserved. None where it would start; a host with no bound and a
    /// stream with none have room
    /// (flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room).
    fn room_lacking(&self, place: &PlaceRecord) -> Option<Lacking> {
        let queue = self.queue();
        let stream = &place.stream.name;
        if queue
            .waiting
            .iter()
            .any(|waiting| &waiting.stream == stream)
        {
            return Some(Lack::Room.of(format!("a stage waits for room in the stream {stream}")));
        }
        let label = self.label_of(place).map(|label| label.name);
        let words = match queue.wants(stream, label.as_deref(), None)? {
            RoomWanted::Stream { stream, bound } => {
                format!("the stream {stream} runs its bound of {bound} agents")
            }
            RoomWanted::KeptFree { stream, labels } => format!(
                "the room left in the stream {stream} is held reserved for {}",
                crate::answer::and_list(&labels)
            ),
            RoomWanted::Pool { pool, .. } => {
                format!("no account of the pool {pool} is usable now")
            }
            RoomWanted::Host => "the host runs its bound of agents".to_string(),
        };
        Some(Lack::Room.of(words))
    }
}
