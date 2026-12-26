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
//! (a-host-declines-an-offer-once-for-each-lack-it-names). It launches a
//! place only from its take that is settled and the first of its lease in
//! the store's settled order, while the lease is live by its clock
//! (flume-host-launches-a-place-only-from-the-first-settled-take-of-its-lease).
//! It drops a place of its own whose launch the settled order offers at a
//! newer lease (a-host-has-no-runner,
//! a-launch-granted-again-starts-from-its-base). Once a place of a launch
//! landed, on any host and under any lease, it drops each other place of its
//! own of that launch, and takes and declines no offer of it.

use crate::joined::SharedState;
use crate::launch::{Lack, Lacking, Resolving};
use crate::machine::materials::{fingerprint, hidden};
use crate::machine::turn::enumed;
use crate::machine::words::{clean, name, of_host, Known};
use crate::{lock, Engine, RoomWanted};
use flume_events::v10;
use flume_seams::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// git's name of no commit.
const NO_COMMIT: &str = "0000000000000000000000000000000000000000";

/// Each lease's expiry that flume host said a place waits on, by the
/// place's id in the store and the expiry: flume host's one memory, which
/// it gives every engine it builds, since an engine lives one settle, so
/// it says once, for each expiry, that a place waits on its lease
/// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing).
#[derive(Debug, Default)]
pub struct LeaseLapses(Mutex<BTreeSet<(String, String)>>);

impl LeaseLapses {
    /// Whether the lapse of `place`'s lease at `expiry` is new to the
    /// memory, which keeps it from now.
    fn first(&self, place: &str, expiry: &str) -> bool {
        lock(&self.0).insert((place.to_string(), expiry.to_string()))
    }
}

/// What flume host made of one drive's offers at one decision: each take
/// it committed, by its launch, its lease's number and its place's id;
/// each decline it committed, by its launch, its lease's number and its
/// lack; each place it launched from a take, by its id in the store; each
/// launch from a take that flume refused, with its words; each place it
/// dropped for a replaced lease or a landing of its launch, by its id in the store; and what it says
/// in its log of each offer it left, by its launch and its lease's number,
/// with why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OffersDecided {
    pub taken: Vec<(String, i64, String)>,
    pub declined: Vec<(String, i64, Lack)>,
    pub launched: Vec<String>,
    pub refused: Vec<(String, String)>,
    pub dropped: Vec<String>,
    pub left: Vec<(String, i64, String)>,
}

/// Whether the RFC 3339 time `at` is after `now`: an expiry flume cannot
/// read is none.
fn after(at: &str, now: Seconds) -> bool {
    rfc3339_read(at).is_some_and(|at| at > now)
}

/// The places of the launch `launch` with no end, of `places`.
fn working_on<'a>(
    launch: &'a str,
    places: &'a [PlaceFacts],
) -> impl Iterator<Item = &'a PlaceFacts> {
    places.iter().filter(move |place| {
        place.ended.is_none() && place.lease.as_ref().is_some_and(|of| of.launch == launch)
    })
}

/// The end of the first place of the launch `launch` that landed, of
/// `places`.
fn landing_of<'a>(launch: &str, places: &'a [PlaceFacts]) -> Option<&'a EndedFacts> {
    places
        .iter()
        .filter(|place| place.lease.as_ref().is_some_and(|of| of.launch == launch))
        .filter_map(|place| place.ended.as_ref())
        .find(|ended| ended.outcome == "landed")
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
    /// It launches a place from each settled take of the host's that is
    /// the first of its launch's newest lease, while the lease is live and
    /// the store launches no place for it; each decision reads the store
    /// again, so a take launches once across a restart
    /// (every-act-of-flume-is-safe-to-repeat). Before all else of an
    /// offer, it drops each place of its own whose launch the offer offers
    /// at a newer lease, as `flume drop` drops it, its `PlaceEnded`
    /// `dropped` committed under its own lease first. Where a place of the
    /// offer's launch landed, it drops each other place of its own of the
    /// launch in the same way, whatever its lease, and passes over the
    /// offer. It answers what it
    /// took, declined, launched, dropped and left, or why the store's
    /// offers cannot be read.
    pub fn decide_offers(&self, of: &str, host: &str) -> Result<OffersDecided, String> {
        let drive = self.drives.store(of);
        let offers = drive
            .offers()
            .map_err(|why| format!("flume's store {} gives no offers: {why}", drive.id()))?;
        let now = self.host.now();
        let mut decided = OffersDecided::default();
        // The store's places are read once, and only where a lease was
        // replaced.
        let replaced = offers.iter().any(|offer| offer.lease > 1);
        let places = if replaced {
            drive
                .places()
                .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?
        } else {
            vec![]
        };
        for offer in &offers {
            if let Some(landed) = landing_of(&offer.launch, &places) {
                self.drop_landed(of, offer, landed, &places, &mut decided);
                continue;
            }
            if !self.drop_replaced(of, offer, &places, &mut decided) {
                continue;
            }
            let number = offer.lease;
            let live = offer.expires_at(number).is_some_and(|at| after(at, now));
            let first = offer.newest().and_then(NumberFacts::first_take);
            if let Some(take) = first {
                if live && take.host.as_deref() == Some(host) {
                    self.launch_taken(of, offer, &take.place, &mut decided)?;
                }
                continue;
            }
            if !live {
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
                        &of_host(&lacking.words, self.host.login("HOME")),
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
        for (launch, lease, words) in self.store.newly_left(of, &decided.left) {
            self.log(&format!(
                "lease {lease} of the launch {launch} is left for a later look: {words}"
            ));
        }
        Ok(decided)
    }

    /// Drops each place of this host's in the drive `of` that `places`, the
    /// store's, holds under a lease of `offer`'s launch older than its
    /// newest, with no end: as `flume drop` drops it, its `PlaceEnded`
    /// `dropped` committed under its own lease, then its agent ended and
    /// the place tidied
    /// (a-host-has-no-runner, a-launch-granted-again-starts-from-its-base).
    /// A place that this computer does not register is another host's, and
    /// is left. False where a place cannot be read here, which is said: the
    /// offer waits for a decision that reads it, so no new place is launched
    /// beside one that stands.
    fn drop_replaced(
        &self,
        of: &str,
        offer: &OfferFacts,
        places: &[PlaceFacts],
        decided: &mut OffersDecided,
    ) -> bool {
        let words = format!(
            "planning offered its launch {} again, at lease {}",
            offer.launch, offer.lease
        );
        let mut read = true;
        for place in working_on(&offer.launch, places) {
            if !place
                .lease
                .as_ref()
                .is_some_and(|lease| lease.number < offer.lease)
            {
                continue;
            }
            let id = match self.stands_here(of, &place.id) {
                Ok(Some(held)) => held.place.id.clone(),
                Ok(None) => continue,
                Err(why) => {
                    decided.left.push((
                        offer.launch.clone(),
                        offer.lease,
                        format!("a place whose lease was replaced was not dropped: {why}"),
                    ));
                    read = false;
                    continue;
                }
            };
            let answer = self.drop_for(&id, true, None, &words);
            match answer.refusal() {
                None => {
                    self.log(&format!(
                        "dropped the place {id}: planning offers its launch {} at lease {}",
                        offer.launch, offer.lease
                    ));
                    decided.dropped.push(place.id.clone());
                }
                Some(why) => decided.left.push((
                    offer.launch.clone(),
                    offer.lease,
                    format!("the place {id}, whose lease was replaced, was not dropped: {why}"),
                )),
            }
        }
        read
    }

    /// Drops each place of this host's in the drive `of` that `places`, the
    /// store's, holds with no end and that works on `offer`'s launch, of
    /// which another place ended as `landed` says. One that the merge queue
    /// holds a submission of is settled first, so where it landed too it
    /// reads its own landing and ends by it. A place that
    /// cannot be read or dropped is said, and tried again at the next
    /// decision.
    fn drop_landed(
        &self,
        of: &str,
        offer: &OfferFacts,
        landed: &EndedFacts,
        places: &[PlaceFacts],
        decided: &mut OffersDecided,
    ) {
        let at = landed
            .commit
            .as_ref()
            .map_or(String::new(), |commit| format!(" at {commit}"));
        let words = format!("another place of its launch {} landed{at}", offer.launch);
        let mut left = |why: String| {
            let words = format!("a place of a launch that landed was not dropped: {why}");
            decided
                .left
                .push((offer.launch.clone(), offer.lease, words));
        };
        for place in working_on(&offer.launch, places) {
            let settled = self.stands_here(of, &place.id).and_then(|held| {
                let Some(held) = held else {
                    return Ok(None);
                };
                if held.submission.submits == 0 || held.submission.due {
                    return Ok(Some(held));
                }
                self.settle_place(&held.place.id);
                self.stands_here(of, &place.id)
            });
            let id = match settled {
                Ok(Some(held)) => held.place.id.clone(),
                Ok(None) => continue,
                Err(why) => {
                    left(why);
                    continue;
                }
            };
            match self.drop_for(&id, true, None, &words).refusal() {
                None => {
                    self.log(&format!("dropped the place {id}: {words}"));
                    decided.dropped.push(place.id.clone());
                }
                Some(why) => left(format!("the place {id}: {why}")),
            }
        }
    }

    /// The place `id` of the drive `of` where this computer holds it and
    /// its work is not over, or why it cannot be read.
    fn stands_here(&self, of: &str, id: &str) -> Result<Option<SharedState>, String> {
        let held = self.held_here(of, id)?;
        Ok(held.filter(|held| matches!(held.phase, Phase::Making { .. } | Phase::Live)))
    }

    /// Launches the place `place` of the host's first settled take of
    /// `offer`'s newest lease in the drive `of`, where the store launches
    /// no place for it: the offer's launch, its place under the take's id,
    /// its `PlaceLaunched` naming the lease, and no recipient
    /// (a-place-launched-from-an-offer-names-no-recipient). A launch flume
    /// refuses after its `PlaceLaunched` ends `refused` as any launch
    /// does; one it refuses before then commits the place's
    /// `PlaceLaunched` and its `PlaceEnded` `refused` in one commit, so no
    /// lease stays held by no place, and flume host says the refusal's
    /// words in one line. Each is answered with its words. Where the store
    /// cannot be read after a launch that failed, whether the place was
    /// launched is not known: nothing is refused, and the next decision
    /// reads it again. It is why where the store, or this computer's own,
    /// cannot be read for the place.
    fn launch_taken(
        &self,
        of: &str,
        offer: &OfferFacts,
        place: &str,
        decided: &mut OffersDecided,
    ) -> Result<(), String> {
        // One look at a time launches the take or ends it as refused, as one
        // ask of a launch with an id does ([`Engine::launch_once`]).
        let turn = PlaceId::new(format!("launch {}", offer.launch));
        let _turn = self.host.settle_lock(&turn, true);
        // The lease can have run out while this look waited.
        let live = offer.expires_at(offer.lease);
        if !live.is_some_and(|at| after(at, self.host.now())) {
            return Ok(());
        }
        let drive = self.drives.store(of);
        let launched = || {
            let read = drive.place(place).map(|place| place.is_some());
            read.map_err(|why| {
                format!(
                    "flume's store {} cannot be read for the place {place}: {why}",
                    drive.id()
                )
            })
        };
        if launched()? {
            return Ok(());
        }
        // No launch is refused for good because this computer's own store
        // cannot be read now.
        self.held_here(of, place)?;
        let lease = LeaseFacts {
            launch: offer.launch.clone(),
            number: offer.lease,
        };
        let made = self
            .offered_launch(of, offer, Resolving::Taken)
            .and_then(|launch| {
                // A launch from a won take reads its base as a launch
                // does.
                let resolution =
                    self.resolve_launch(&launch, None, None, None, None, Resolving::Taken)?;
                Ok((launch, resolution))
            })
            .map_err(|lacking| lacking.words)
            .and_then(|(launch, mut resolution)| {
                resolution.held.trace = Some(TraceHeld {
                    trace: place.to_string(),
                    span: self.new_id(16),
                    from: self.host.now(),
                    ended: None,
                });
                self.make_resolved(&launch, resolution, Some(&lease))
            });
        match made {
            Ok(held) => {
                self.keep_origin(&held);
                self.log(&format!(
                    "launched the place {} from lease {} of the launch {}",
                    held.place.id, lease.number, lease.launch
                ));
                decided.launched.push(place.to_string());
            }
            Err(words) => {
                let launched = match launched() {
                    Ok(launched) => launched,
                    Err(why) => {
                        let words = format!("{words}; {why}").replace('\n', " ");
                        decided.left.push((lease.launch, lease.number, words));
                        return Ok(());
                    }
                };
                if !launched {
                    if let Err(why) = self.registers_refused(of, offer, place) {
                        let words = format!("{words}; {why}").replace('\n', " ");
                        decided.left.push((lease.launch, lease.number, words));
                        return Ok(());
                    }
                    // A take whose end does not stand is not refused: a later
                    // look decides it again.
                    let refused = self.refused_take(of, offer, place, &lease, &words);
                    if let Err(why) = drive.commit(&refused) {
                        let store = drive.id();
                        let words =
                            format!("{words}; flume's store {store} refused its end: {why}");
                        let words = words.replace('\n', " ");
                        decided.left.push((lease.launch, lease.number, words));
                        return Ok(());
                    }
                }
                let line = words.replace('\n', " ");
                self.log(&format!(
                    "flume refused the launch of lease {} of the launch {} as the place {place}: {line}",
                    lease.number, lease.launch
                ));
                decided.refused.push((place.to_string(), line));
            }
        }
        Ok(())
    }

    /// Registers the refused place `place` of `offer`, in the drive `of`, on
    /// this computer and lets go of it, once: the host that registered a place
    /// answers its moves and live controls. No folder of it was made, so
    /// its path is flume's own folder for its id, and that stands for the
    /// repository's too where the host keeps no clone.
    fn registers_refused(&self, of: &str, offer: &OfferFacts, place: &str) -> Result<(), String> {
        let host = self.drives.host_records();
        if !host.records_of(place)?.is_empty() {
            return Ok(());
        }
        let folder = self.store.folder(&PlaceId::new(place));
        let clone = self.host.clone_of(&offer.offer.repository);
        let at = rfc3339_of(self.host.now());
        let cause = self.new_id(32);
        host.record(&[
            host_store::v1::PlaceRegistered {
                at: at.clone().into(),
                cause: cause.clone().into(),
                drive_id: of.to_string().into(),
                location_path: folder.clone().into(),
                path: folder.clone().into(),
                place: place.to_string().into(),
                repository_path: clone.unwrap_or(folder).into(),
            }
            .into(),
            host_store::v1::PlaceUnregistered {
                at: at.into(),
                cause: cause.into(),
                place: place.to_string().into(),
            }
            .into(),
        ])
    }

    /// The events of a launch from the host's won take of `offer`, as the
    /// place `place` under `lease`, that flume refused before its
    /// `PlaceLaunched`: the place's `PlaceLaunched`, with the offer's name,
    /// kind and repository, the base offered, else the clone's default
    /// branch, else `HEAD`, no branch, the offer's priority and the stream
    /// that the launch would have asked in the drive `of`
    /// ([`Engine::stream_asked`]), then its `PlaceEnded` `refused` with
    /// `words`, why flume refused it, both at the host's time, to commit as one
    /// (a-places-end-reaches-the-cloud-as-an-event-in-flumes-store). The
    /// launch settled no kind and no settings, so the files that it names
    /// say so and are kept nowhere; and where this host holds no commit of
    /// the base, its revision is [`NO_COMMIT`].
    pub(crate) fn refused_take(
        &self,
        of: &str,
        offer: &OfferFacts,
        place: &str,
        lease: &LeaseFacts,
        words: &str,
    ) -> Vec<Event> {
        let offered = &offer.offer;
        let at = rfc3339_of(self.host.now());
        let folder = self.host.clone_of(&offered.repository);
        let base = offered
            .base
            .clone()
            .or_else(|| {
                folder
                    .as_deref()
                    .and_then(|folder| self.history.default_branch(folder).ok())
            })
            .unwrap_or_else(|| "HEAD".to_string());
        // A host that keeps no clone of the repository knows it by the
        // address the offer gives, and a kind that does not read names no
        // selector's kind but its own words.
        let repository = match &folder {
            Some(folder) => self.repository_name(folder),
            None => RepositoryName {
                address: Some(offered.repository.clone()),
                folder: offered.repository.clone(),
            },
        };
        let named = self.resolver.kinds().read_named(&offered.kind).ok();
        let kind = named
            .as_ref()
            .map_or(&offered.kind, |named| &named.name)
            .clone();
        let source = named.and_then(|named| named.source);
        let stream = self.stream_asked(offered.stream.as_deref(), &repository, &kind, of);
        let held = |folder: &String| self.history.origin_held(folder, &base);
        let (base_source, held) = match folder.as_ref().map(held) {
            Some(OriginBranch::At { revision }) => (v10::BaseSource::Origin, Some(revision)),
            Some(OriginBranch::Lacks) => (v10::BaseSource::OriginLacks, None),
            _ => (v10::BaseSource::NoOrigin, None),
        };
        let own = |folder: &String| self.history.head(folder, &base);
        let revision = held.or_else(|| folder.as_ref().and_then(own));
        let known = Known {
            repository: folder,
            home: self.host.login("HOME"),
            ..Known::default()
        };
        let lease_named = v10::LeaseOrNone(Some(v10::LeaseOrNoneInner {
            launch_id: lease.launch.clone().into(),
            lease_number: lease.number.into(),
        }));
        // What flume settled of it, which is nothing, by a name that no other
        // launch has.
        let unsettled = |of: &str| hidden(of, &self.host.secret().0);
        let launched = v10::PlaceLaunched {
            at: at.clone().into(),
            base_branch: base.into(),
            base_revision: revision
                .map_or_else(|| NO_COMMIT.to_string(), |of| of.0)
                .into(),
            base_source,
            binding: v10::Binding {
                change: None.into(),
                claims: None.into(),
                merge_queue: None.into(),
                place: None.into(),
            },
            branch: String::new().into(),
            brief: Some(offered.brief.as_str())
                .filter(|brief| !brief.is_empty())
                .map(|brief| v10::TextOrNoneInner {
                    full_text_file: None.into(),
                    text: clean(brief, &known).words.into(),
                })
                .into(),
            cause: self.new_id(32).into(),
            claims_origin: None.into(),
            declared_by: v10::DeclaredBy::Launch,
            delivery_key_random_part: self.new_id(8).into(),
            fix_kind: None.into(),
            fix_reference: None.into(),
            intent: offered
                .intent
                .as_deref()
                .map(|intent| v10::IntentOrNoneInner {
                    digest: None.into(),
                    name: name(intent).into(),
                })
                .into(),
            kind: name(&kind).into(),
            kind_file: fingerprint(&unsettled("no kind")).into(),
            kind_source: v10::KindSource {
                hash: None.into(),
                identity: offered.kind.clone().into(),
                revision: None.into(),
                source: name(source.as_deref().unwrap_or(&kind)).into(),
            },
            launch_id: Some(lease.launch.clone()).into(),
            lease: lease_named.clone(),
            mark: None.into(),
            notes_reference: None.into(),
            params_file: None.into(),
            place_id: place.to_string().into(),
            place_name: name(&offered.name).into(),
            planned_work: None.into(),
            priority: offered.priority.into(),
            priority_control: None.into(),
            priority_source: v10::PrioritySource::Offer,
            promotion_policy: v10::PromotionPolicy::Auto,
            recipients: vec![],
            recipients_source: v10::RecipientsSource {
                address_source: None.into(),
                source_kind: v10::RecipientsFrom::Launch,
                standing_agent: None.into(),
            },
            repository: Some(offered.repository.clone()).into(),
            role: None.into(),
            settings_file: fingerprint(&unsettled("no settings")).into(),
            stages: vec![],
            stall_after_seconds: i64::try_from(STALL_AFTER).unwrap_or(i64::MAX).into(),
            stream: stream.name.into(),
            stream_control: None.into(),
            stream_selector: None.into(),
            stream_source: enumed(&stream.from),
            takes_base_after_landing: false.into(),
            template_file: None.into(),
            uses_merge_queue: false.into(),
        };
        let ended = v10::PlaceEnded {
            at: at.into(),
            cause: self.new_id(32).into(),
            landed_revision: None::<String>.into(),
            branch_head: None::<String>.into(),
            is_branch_kept: false.into(),
            had_nothing_to_land: false.into(),
            launch_id: Some(lease.launch.clone()).into(),
            lease: lease_named,
            outcome: v10::Ended::Refused,
            place_id: place.to_string().into(),
            reason: Some(v10::TextOrNoneInner {
                full_text_file: None::<String>.into(),
                text: clean(words, &known).words.into(),
            })
            .into(),
        };
        vec![launched.into(), ended.into()]
    }

    /// Why the place `held` starts no stage run and submits nothing now:
    /// the place's own launch names a lease, and the newest expiry that the
    /// store's offers give at the lease's number is at or before the host's
    /// clock; or the place's state cannot be read for its lease, which is no
    /// leave to go on. None where it names none, where its lease
    /// is live, and where the store's offers cannot be read, as a
    /// command's engine's cannot, flume host alone reading them; a
    /// renewal at its number lets it go on. Its running agent goes on.
    /// flume host says once, for each expiry, that the place waits on its
    /// lease
    /// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing,
    /// planning-renews-a-taken-lease-while-its-host-is-alive,
    /// the-drive-gives-its-leases-a-grace-after-an-outage).
    pub(crate) fn lease_lapsed(&self, held: &HeldState) -> Option<String> {
        if crate::drive::drive_of(&held.place) == LOCAL_DRIVE {
            return None;
        }
        let place = &held.place.id;
        if let Err(why) = self.store.read_or_why(place) {
            return Some(format!(
                "the place {place} cannot be read for its lease, so it starts and submits nothing until it can: {why}"
            ));
        }
        let state = self.store.place_state(place)?;
        let lease = state.lease.as_ref()?;
        let offers = self.drive_of(&held.place).offers().ok()?;
        let expiry = offers
            .iter()
            .find(|offer| offer.launch == lease.launch)?
            .expires_at(lease.number)?
            .to_string();
        if after(&expiry, self.host.now()) {
            return None;
        }
        let words = format!(
            "the place {} waits on its lease {} of the launch {}, which expired at {expiry} by this host's clock: it starts and submits nothing until planning renews it",
            held.place.id, lease.number, lease.launch
        );
        if self.lapses.first(&state.id, &expiry) {
            self.log(&words);
        }
        Some(words)
    }

    /// The launch that `offer` gives in the drive `of`: in the host's one
    /// clone of its repository, by its address, on its base or the
    /// clone's default branch, with its kind, name, brief, stream,
    /// priority, intent and held submission, and no recipient
    /// (flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
    /// No clone there, or no base the clone gives, is the lack
    /// `repository`. A decision, `resolving` [`Resolving::Offered`], reads
    /// an offer naming no base at the branch [`Engine::decided_branch`]
    /// gives; the launch from a take records the default branch as every
    /// launch does.
    pub(crate) fn offered_launch(
        &self,
        of: &str,
        offer: &OfferFacts,
        resolving: Resolving,
    ) -> Result<Launch, Lacking> {
        let offered = &offer.offer;
        let folder = self.host.clone_of(&offered.repository).ok_or_else(|| {
            Lack::Repository.of(format!(
                "this host keeps no clone of {} under the root of its clones",
                offered.repository
            ))
        })?;
        let base = match &offered.base {
            Some(base) => base.clone(),
            // A decision is a read, and records nothing: it decides at a
            // branch the copy names (flumes-reads-start-no-git-process).
            None if resolving == Resolving::Offered => {
                self.decided_branch(&folder).map_err(|reason| {
                    Lack::Repository.of(format!(
                        "the clone of {} at {folder} names no branch, and the offer names no base: {reason}",
                        offered.repository
                    ))
                })?
            }
            None => self.launch_default_branch(&folder).map_err(|reason| {
                Lack::Repository.of(format!(
                    "the clone of {} at {folder} names no default branch, and the offer names no base: {reason}",
                    offered.repository
                ))
            })?,
        };
        if offered.hold_submission {
            return Err(Lack::Kind.of(
                "the offer asks for its submission to be held, and work has no hold: name the work that comes first, or the promotion policy manual"
                    .into(),
            ));
        }
        Ok(Launch {
            repository: folder,
            kind: offered.kind.clone(),
            name: offered.name.clone(),
            base,
            brief: (!offered.brief.is_empty()).then(|| offered.brief.clone()),
            priority: offered.priority,
            priority_from: PriorityFrom::Offer,
            stream: offered.stream.clone(),
            intent: offered.intent.clone(),
            drive: Some(of.to_string()),
            id: Some(offer.launch.clone()),
            ..Launch::default()
        })
    }

    /// The launch's own resolution of `offer` in the drive `of`, with no
    /// write, its base read as the host's copy holds it, and its stream's
    /// room: nothing, or the first thing the host lacks to run it, in the
    /// order repository, kind, stream, room
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it). A decision is
    /// made at each run of the lead and is a read: it makes no call to a
    /// remote and starts no git process, and records no default branch.
    /// Where the host's copy names none, it decides at a branch the copy
    /// names, and is never declined for that lack alone; the launch from
    /// the take reads the base where the remote holds it and records the
    /// default branch as every launch does
    /// (a-host-fetches-only-for-an-act-even-under-load,
    /// flumes-reads-start-no-git-process).
    fn offer_resolves(&self, of: &str, offer: &OfferFacts) -> Result<(), Lacking> {
        let launch = self.offered_launch(of, offer, Resolving::Offered)?;
        let resolution =
            self.resolve_launch(&launch, None, None, None, None, Resolving::Offered)?;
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
            RoomWanted::Host { .. } => "the host runs its bound of agents".to_string(),
            RoomWanted::Paused {
                stream,
                drive,
                control,
            } => format!(
                "the stream {stream} is paused for the drive {drive}'s places on this host, by the live control {control}"
            ),
            // The queue's room alone is read here, which names neither a
            // stage's conversation, its drive's live controls nor its turn.
            other @ (RoomWanted::Conversation { .. }
            | RoomWanted::ControlsUnread { .. }
            | RoomWanted::Turn { .. }) => other.words(),
        };
        Some(Lack::Room.of(words))
    }
}

#[cfg(test)]
#[path = "tests/offers.rs"]
mod tests;
