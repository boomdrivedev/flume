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
//! one it cannot take by `v10.LaunchDeclined`, naming the first thing in the
//! way, once for each thing, its words giving that thing first where the host
//! lacks nothing, and last when it looks again
//! (a-host-declines-an-offer-once-for-each-lack-it-names). It launches a
//! place only from its take that is settled and the first of its lease in
//! the store's settled order, while the lease is live by its clock
//! (flume-host-launches-a-place-only-from-the-first-settled-take-of-its-lease).
//! It drops a place of its own whose launch the settled order offers at a
//! newer lease, and keeps its branch, from which the newer lease goes on
//! (a-host-has-no-runner,
//! a-launch-granted-again-starts-from-its-base). A later launch of the same
//! planned work, a second try of it, replaces the earlier launch in the same
//! way, and goes on from its branch
//! (a-unit-that-came-back-is-tried-again-or-dropped). One whose branch is
//! refused is taken and ends refused with flume's words, so its work comes
//! back in place of an offer that waits for good. Once a place of a
//! launch, or of another try of its work, landed, on any host and under any
//! lease, it drops each other place of its own of them, and takes and
//! declines no offer of the launch.

use crate::acts::landed_as;
use crate::amendments::runs_no_agent;
use crate::joined::{Passing, SharedState};
use crate::launch::{Again, Cause, Lack, Lacking, Resolving, Unmade};
use crate::machine::words::{clean, of_host, Known};
use crate::{lock, Act, Answer, Engine, RoomWanted};
use flume_events::v10;
use flume_seams::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// How long after flume host decided every offer it decides them all again.
/// It is the lead's own wait, so what stood in an offer's way is seen gone
/// within it, with no new offer.
pub const LOOKS_AGAIN: Seconds = 60;

/// How long a failure that passes, such as a merge queue that cannot be read,
/// stands in the way of an offer before the offer is declined for it. A
/// shorter one is over before anybody could act on it.
pub(crate) const STANDS_AFTER: Seconds = 10 * 60;

/// When an offer that waits is looked at again, in the words that end a
/// decline and that the log and status give.
pub fn looks_again() -> String {
    format!("about every {LOOKS_AGAIN} seconds, and at each change of the drive's offers")
}

/// Each lease's expiry that flume host said a place waits on, by the
/// place's id in the store and the expiry: flume host's one memory, which
/// it gives every engine it builds, since an engine lives one settle, so
/// it says once, for each expiry, that a place waits on its lease
/// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing).
/// It holds the words of a submit that waits on an unread record the same
/// way, by the place's id and the words.
#[derive(Debug, Default)]
pub struct LeaseLapses(Mutex<BTreeSet<(String, String)>>);

impl LeaseLapses {
    /// Whether the lapse of `place`'s lease at `expiry` is new to the
    /// memory, which keeps it from now.
    pub(crate) fn first(&self, place: &str, expiry: &str) -> bool {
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

/// Whether `place` is of `offer`'s launch, or of one of `before`, the
/// earlier tries of its work.
fn works_on(offer: &OfferFacts, before: &[&OfferFacts], place: &PlaceFacts) -> bool {
    place.lease.as_ref().is_some_and(|lease| {
        lease.launch == offer.launch || before.iter().any(|of| of.launch == lease.launch)
    })
}

/// Words for the landing of the first place of `offer`'s launch, or of one of
/// `before`, the earlier tries of its work, that landed, of `places`: a unit
/// is merged by a landing in any try of it
/// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
fn landing_of(offer: &OfferFacts, before: &[&OfferFacts], places: &[PlaceFacts]) -> Option<String> {
    let works = places.iter().filter(|place| works_on(offer, before, place));
    let landed = works.filter_map(|place| Some((place.lease.as_ref()?, place.ended.as_ref()?)));
    let (lease, ended) = landed
        .into_iter()
        .find(|(_, ended)| ended.outcome == "landed")?;
    let commit = ended.commit.as_ref();
    let at = commit.map_or(String::new(), |commit| format!(" at {commit}"));
    Some(format!(
        "another place of its work landed{at}, of the launch {}",
        lease.launch
    ))
}

/// What the worktree that holds `holds` holds, in words.
fn holds_words(holds: &Holds) -> String {
    let named = |what: &str, files: &[String]| {
        (!files.is_empty()).then(|| format!("{what}: {}", files.join(", ")))
    };
    let lock = holds.lock.as_ref().map(|lock| format!("a lock: {lock}"));
    let words = [
        named("files changed and not committed", &holds.uncommitted),
        named("files neither committed nor ignored", &holds.untracked),
        lock,
    ];
    let words: Vec<String> = words.into_iter().flatten().collect();
    format!("it holds {}", words.join("; "))
}

/// The tries of the work of the offer at `at` that `offers`, in the order in
/// which each was first offered, hold before it.
fn tries_before(offers: &[OfferFacts], at: usize) -> Vec<&OfferFacts> {
    let earlier = offers[..at].iter();
    earlier
        .filter(|of| offers[at].tries_the_work_of(of))
        .collect()
}

/// Whether `place` is of a lease that `offer` replaces: an older one of its
/// launch, or one of a launch of `before`, the earlier tries of its work.
/// One that took that lease in its own id goes on under it.
fn replaces(offer: &OfferFacts, before: &[&OfferFacts], place: &PlaceFacts) -> bool {
    let first = offer.newest().and_then(NumberFacts::first_take);
    if first.is_some_and(|take| take.place == place.id) {
        return false;
    }
    place.lease.as_ref().is_some_and(|lease| {
        (lease.launch == offer.launch && lease.number < offer.lease)
            || before.iter().any(|of| of.launch == lease.launch)
    })
}

/// The elaboration that `offer` runs, none for work of none.
fn elaboration_of(offer: &OfferFacts) -> Option<&str> {
    offer.offer.elaboration.as_deref()
}

/// Whether the offer at `at` of `offers` is a later launch of the elaboration
/// that `place` runs, of `places`, the store's, at `now`: one that was offered
/// after the place's own launch. A place whose launch no offer gives, as one
/// that a sent note launched, is earlier than an offer that still stands: one
/// whose place works, or whose lease is live with no take
/// (an-open-elaboration-stays-with-its-computer).
fn moves_on(
    offers: &[OfferFacts],
    at: usize,
    place: &PlaceFacts,
    places: &[PlaceFacts],
    now: Seconds,
) -> bool {
    let offer = &offers[at];
    let same = place.launch.elaboration.as_deref();
    if same.is_none() || elaboration_of(offer) != same {
        return false;
    }
    let lease = place.lease.as_ref().map(|lease| &lease.launch);
    let launch = lease.or(place.launch.launch_id.as_ref());
    if launch == Some(&offer.launch) {
        return false;
    }
    if let Some(own) = offers.iter().position(|of| Some(&of.launch) == launch) {
        return own < at;
    }
    match offer.newest().and_then(NumberFacts::first_take) {
        Some(take) => {
            let taken = places.iter().find(|place| place.id == take.place);
            taken.is_none_or(|taken| taken.ended.is_none())
        }
        None => offer
            .expires_at(offer.lease)
            .is_some_and(|expiry| after(expiry, now)),
    }
}

/// Where the places of the leases before the newest of `offer`, and of each
/// of `before`, the earlier tries of its work, ran, of `places`, the
/// store's, for the host `host`. A place that a computer
/// refused made no branch. One of this host's counts once it was launched,
/// and one of another's once its lease was taken, since that computer can
/// have opened its branch and gone to sleep before its launch reached here.
fn ran_before(
    offer: &OfferFacts,
    before: &[&OfferFacts],
    places: &[PlaceFacts],
    host: &str,
) -> Again {
    let mut again = Again::default();
    let earlier = offer.leases.iter().filter(|of| of.number < offer.lease);
    let earlier = earlier.chain(before.iter().flat_map(|of| &of.leases));
    for take in earlier.filter_map(NumberFacts::first_take) {
        let place = places.iter().find(|place| place.id == take.place);
        let ended = place.and_then(|place| place.ended.as_ref());
        if ended.is_some_and(|ended| ended.outcome == "refused") {
            continue;
        }
        match take.host.as_deref() == Some(host) {
            true => again.here |= place.is_some(),
            false => again.elsewhere = true,
        }
    }
    again
}

/// One look at the offers of a drive's store, as the host that decides them.
struct Look<'a> {
    drive: &'a dyn DriveStore,
    host: &'a str,
    now: Seconds,
    /// The failures that pass which the look before found.
    was: Vec<Passing>,
    /// Those that this one found.
    passing: Vec<Passing>,
}

impl Look<'_> {
    /// Whether `lacking`, which stands in the way of `offer`, is to be told
    /// now: at once, or once it stood for [`STANDS_AFTER`] where it passes.
    fn stands(&mut self, offer: &OfferFacts, lacking: &Lacking) -> bool {
        if !lacking.passes {
            return true;
        }
        let key = (offer.launch.clone(), lacking.cause);
        let before = self.was.iter().find(|(of, _)| *of == key);
        let since = before.map_or(self.now, |(_, since)| *since);
        self.passing.push((key, since));
        self.now - since >= STANDS_AFTER
    }

    /// Keeps what stood in the way of `offer`, whose lease ran out and which
    /// planning can offer at its next one, for as long as it would have to
    /// stand anew.
    fn lapses(&mut self, offer: &OfferFacts) {
        let expiry = offer.expires_at(offer.lease).and_then(rfc3339_read);
        if expiry.is_some_and(|at| self.now - at < STANDS_AFTER) {
            let of = self.was.iter().filter(|((of, _), _)| *of == offer.launch);
            self.passing.extend(of.cloned());
        }
    }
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
    /// `v10.LaunchDeclined` with the first lack and its words, where the
    /// store speaks version 10 and no decline of the lease by the host names
    /// the same thing, the words naming what stands in the way ([`Cause`]) and
    /// when the offer is looked at again; a store that does not speak version
    /// 10 is given no decline
    /// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
    /// A failure that passes, and an older place that still stands, are
    /// declined once they stood for [`STANDS_AFTER`].
    /// It launches a place from each settled take of the host's that is
    /// the first of its launch's newest lease, while the lease is live and
    /// the store launches no place for it; each decision reads the store
    /// again, so a take launches once across a restart
    /// (every-act-of-flume-is-safe-to-repeat). Before all else of an
    /// offer, it drops each place of its own whose launch the offer offers
    /// at a newer lease, or whose work it offers again as a later launch, as
    /// `flume drop` drops it, its `PlaceEnded` `dropped` committed under its
    /// own lease first. It takes and launches nothing of a launch whose work
    /// a later launch tries again. Where a place of the
    /// offer's launch landed, it drops each other place of its own of the
    /// launch in the same way, whatever its lease, and passes over the
    /// offer; so it does where a place of an earlier try of its work landed.
    /// A later try whose branch is refused is taken all the same: the launch
    /// from its take is refused with those words, which end it. An offer, a
    /// take or a decline that does not read is left with why, once, and holds
    /// up no other launch; its own launch is neither taken nor launched while
    /// it can be a newer lease or another host's take. It answers what it
    /// took, declined, launched, dropped and left, or why the store's
    /// offers cannot be read.
    pub fn decide_offers(&self, of: &str, host: &str) -> Result<OffersDecided, String> {
        let drive = self.drives.store(of);
        let offers = drive
            .offers()
            .map_err(|why| format!("flume's store {} gives no offers: {why}", drive.id()))?;
        let unread = drive
            .unread_offers()
            .map_err(|why| format!("flume's store {} gives no offers: {why}", drive.id()))?;
        let now = self.host.now();
        let mut decided = OffersDecided::default();
        for of in &unread {
            let expired = of.expires_at.as_deref().and_then(rfc3339_read);
            if of.is_offer() && expired.is_some_and(|at| at <= now) {
                continue;
            }
            let words = format!(
                "its {} does not read, so nothing is done from it: {}",
                of.name, of.why
            );
            decided.left.push((
                of.launch.clone().unwrap_or_else(|| "unknown".into()),
                of.lease.unwrap_or_default(),
                words.replace('\n', " "),
            ));
        }
        let tries: Vec<_> = (0..offers.len())
            .map(|at| tries_before(&offers, at))
            .collect();
        // The store's places are read once, and only where a lease was
        // replaced.
        let replaced = offers
            .iter()
            .any(|offer| offer.lease > 1 || elaboration_of(offer).is_some())
            || tries.iter().any(|before| !before.is_empty());
        let places = if replaced {
            drive
                .places()
                .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?
        } else {
            vec![]
        };
        // Read only where an offer names an elaboration, which alone can be
        // closed (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
        let closes = match offers.iter().any(|offer| offer.offer.elaboration.is_some()) {
            true => drive.close_requests().map_err(|why| {
                format!(
                    "flume's store {} gives no requests to close: {why}",
                    drive.id()
                )
            })?,
            false => vec![],
        };
        let mut look = Look {
            drive: drive.as_ref(),
            host,
            now,
            was: self.store.passing(of),
            passing: vec![],
        };
        for (at, (offer, before)) in offers.iter().zip(&tries).enumerate() {
            if let Some(landed) = landing_of(offer, before, &places) {
                self.drop_landed(of, offer, before, &landed, &places, &mut decided);
                continue;
            }
            // The later try goes on from what this one left.
            let later = tries.iter().flatten();
            if later.into_iter().any(|of| of.launch == offer.launch) {
                continue;
            }
            // So it does from an elaboration's earlier launch, whose place is
            // the later one's to drop.
            let same = elaboration_of(offer);
            let mut later = offers[at + 1..].iter();
            if same.is_some() && later.any(|of| elaboration_of(of) == same) {
                continue;
            }
            if self.goes_on_here(of, offer, &places, host, &mut decided)? {
                continue;
            }
            let moved = |place: &PlaceFacts| moves_on(&offers, at, place, &places, now);
            let stands = self.drop_replaced(of, offer, before, &places, moved, &mut decided);
            if unread.iter().any(|of| of.holds_back(offer)) {
                continue;
            }
            if closes.iter().any(|of| of.launch == offer.launch) {
                continue;
            }
            let number = offer.lease;
            let again = ran_before(offer, before, &places, host);
            let live = offer.expires_at(number).is_some_and(|at| after(at, now));
            let first = offer.newest().and_then(NumberFacts::first_take);
            // An offer that names another computer is that one's alone: this
            // one neither takes nor declines it.
            let named = offer.offer.host.as_deref();
            let others = named.is_some_and(|named| named != host);
            if !live && first.is_none() {
                look.lapses(offer);
            }
            if let Some(why) = stands {
                if live && first.is_none() && !others {
                    let lacking = Lacking {
                        passes: true,
                        ..Cause::Earlier.of(why)
                    };
                    self.decline(&mut look, offer, &lacking, &mut decided);
                }
                continue;
            }
            if let Some(take) = first {
                if live && take.host.as_deref() == Some(host) {
                    self.launch_taken(of, offer, &take.place, again, &mut decided)?;
                }
                continue;
            }
            if !live || others {
                continue;
            }
            let resolved = match self.offer_resolves(of, offer, again) {
                // A decline leaves the offer open and its work waiting for a
                // computer for good, so the take ends it as refused.
                Err(lacking) if lacking.cause == Some(Cause::Branch) && !before.is_empty() => {
                    Ok(())
                }
                resolved => resolved,
            };
            match resolved {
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
                    if !self.decline(&mut look, offer, &lacking, &mut decided) {
                        decided
                            .left
                            .push((offer.launch.clone(), number, lacking.said()));
                    }
                }
            }
        }
        self.store.keep_passing(of, look.passing);
        for (launch, lease, words) in self.store.newly_left(of, &decided.left) {
            self.log(&format!(
                "lease {lease} of the launch {launch} is left for a later look, {}: {words}",
                looks_again()
            ));
        }
        Ok(decided)
    }

    /// Declines `offer`, which `lacking` stands in the way of, where the store
    /// speaks version 10, no decline of the lease by this host names the same
    /// thing, and it stands long enough ([`Look::stands`]). False where it
    /// does not, and the offer is left as it is
    /// (a-host-declines-an-offer-once-for-each-lack-it-names).
    fn decline(
        &self,
        look: &mut Look,
        offer: &OfferFacts,
        lacking: &Lacking,
        decided: &mut OffersDecided,
    ) -> bool {
        let (drive, number) = (look.drive, offer.lease);
        let stands = look.stands(offer, lacking);
        let told = offer.newest().is_some_and(|newest| {
            newest
                .declines_by(look.host)
                .any(|before| lacking.was_told_by(before))
        });
        if told || !stands || !drive.speaks(DECLINES) {
            return false;
        }
        let words = format!(
            "{}. This computer looks again {}, and takes the launch with no new offer once nothing is in the way and its lease still stands",
            lacking.said(),
            looks_again()
        );
        let decline = launch_declined_event(
            &offer.launch,
            number,
            look.host,
            lacking.lack.word(),
            &of_host(&words, self.host.login("HOME")),
            &rfc3339_of(look.now),
        );
        match drive.commit(&[decline]) {
            Ok(0) => {}
            Ok(_) => {
                self.log(&format!(
                    "declined lease {number} of the launch {}, {}: {words}",
                    offer.launch,
                    match lacking.cause {
                        Some(_) => "which it cannot start now".to_string(),
                        None => format!("lacking its {}", lacking.lack.word()),
                    }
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
        true
    }

    /// Drops each place of this host's in the drive `of` that `places`, the
    /// store's, holds under a lease of `offer`'s launch older than its
    /// newest, or of a launch of `before`, the earlier tries of its work, or
    /// that `moved` says runs an earlier launch of its elaboration,
    /// with no end: as `flume drop` drops it, its `PlaceEnded`
    /// `dropped` committed under its own lease, then its agent ended and
    /// the place tidied
    /// (a-host-has-no-runner, a-launch-granted-again-starts-from-its-base).
    /// A place that this computer does not register is another host's, and
    /// is left. Why, while one cannot be read or dropped here, or stands
    /// untidied, one with an end too, as where it holds files that are not
    /// committed. The offer then waits for a decision that finds it gone, so
    /// no new place is refused where the old one stands, and it says why.
    fn drop_replaced(
        &self,
        of: &str,
        offer: &OfferFacts,
        before: &[&OfferFacts],
        places: &[PlaceFacts],
        moved: impl Fn(&PlaceFacts) -> bool,
        decided: &mut OffersDecided,
    ) -> Option<String> {
        let mut stands = None;
        for place in places {
            let words = if replaces(offer, before, place) {
                format!(
                    "planning offered its launch {} again, at lease {}",
                    offer.launch, offer.lease
                )
            } else if moved(place) {
                format!(
                    "the drive offered a later launch of its elaboration, {}",
                    offer.launch
                )
            } else {
                continue;
            };
            let waits = match self.drop_older(of, place, &words, decided) {
                Ok(()) => self.untidied(of, &place.id),
                Err(why) => Some(why),
            };
            if let Some(why) = waits {
                let left = (offer.launch.clone(), offer.lease, why.clone());
                decided.left.push(left);
                stands.get_or_insert(why);
            }
        }
        stands
    }

    /// Whether the place of `offer`'s launch, which runs an elaboration and
    /// stands on this host, goes on under the launch's newest lease: a lease
    /// that nobody took is taken in the place's own id, and nothing of the
    /// place is dropped
    /// (an-open-elaboration-stays-with-its-computer). False where no such place
    /// stands here, where another place took the lease, and where the offer
    /// names another computer, for which the old place goes.
    fn goes_on_here(
        &self,
        of: &str,
        offer: &OfferFacts,
        places: &[PlaceFacts],
        host: &str,
        decided: &mut OffersDecided,
    ) -> Result<bool, String> {
        if elaboration_of(offer).is_none() {
            return Ok(false);
        }
        let of_offer = |place: &&PlaceFacts| {
            let lease = place.lease.as_ref();
            lease.is_some_and(|lease| lease.launch == offer.launch && lease.number < offer.lease)
        };
        let mut open = places.iter().filter(|place| place.ended.is_none());
        let Some(place) = open.find(of_offer) else {
            return Ok(false);
        };
        let first = offer.newest().and_then(NumberFacts::first_take);
        if first.is_some_and(|take| take.place != place.id) {
            return Ok(false);
        }
        let named = offer.offer.host.as_deref();
        if first.is_none() && named.is_some_and(|named| named != host) {
            return Ok(false);
        }
        match self.stands_here(of, &place.id) {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(false),
            Err(why) => {
                let left = (offer.launch.clone(), offer.lease, why);
                decided.left.push(left);
                return Ok(true);
            }
        }
        if first.is_some() {
            self.store.goes_on_under(&place.id, offer.lease);
            return Ok(true);
        }
        let now = self.host.now();
        if !(offer.expires_at(offer.lease)).is_some_and(|at| after(at, now)) {
            return Ok(true);
        }
        let (number, launch) = (offer.lease, offer.launch.clone());
        let take = lease_taken_event(&launch, number, &place.id, Some(host), &rfc3339_of(now));
        let drive = self.drives.store(of);
        match drive.commit(&[take]) {
            Ok(0) => {}
            Ok(_) => {
                self.log(&format!(
                    "took lease {number} of the launch {launch} for its place {}, which goes on",
                    place.id
                ));
                decided.taken.push((launch, number, place.id.clone()));
            }
            Err(why) => {
                let words = format!("flume's store {} refused the take: {why}", drive.id());
                decided.left.push((launch, number, words));
            }
        }
        Ok(true)
    }

    /// Whether the drive of `place` offers a later launch of the elaboration
    /// that it runs, so what waits in the claim store is the next place's; or
    /// why the drive's offers cannot be read.
    pub(crate) fn elaboration_moves_on(&self, place: &PlaceRecord) -> Result<bool, String> {
        let state = self.store.place_state(&place.id);
        let Some(state) = state.filter(|_| place.elaboration.is_some()) else {
            return Ok(false);
        };
        let drive = self.drive_of(place);
        // Only an offer of the store can move it, and this computer's own
        // drive gets none.
        if crate::drive::drive_of(place) == LOCAL_DRIVE {
            return Ok(false);
        }
        let (offers, places) = (drive.offers()?, drive.places()?);
        let Some(own) = places.iter().find(|own| own.id == state.id) else {
            return Ok(false);
        };
        let now = self.host.now();
        Ok((0..offers.len()).any(|at| moves_on(&offers, at, own, &places, now)))
    }

    /// Whether the drive `of` offers a launch of the elaboration `elaboration`
    /// later than its places, of `places`, the store's, and that launch's
    /// place does not stand yet. A launch that a request closed gives none. Or
    /// why the store cannot be read.
    pub(crate) fn later_launch(
        &self,
        of: &str,
        elaboration: &str,
        places: &[PlaceFacts],
    ) -> Result<bool, String> {
        if of == LOCAL_DRIVE {
            return Ok(false);
        }
        let drive = self.drives.store(of);
        let (offers, closes) = (drive.offers()?, drive.close_requests()?);
        let now = self.host.now();
        let own: Vec<&PlaceFacts> = places
            .iter()
            .filter(|place| place.launch.elaboration.as_deref() == Some(elaboration))
            .collect();
        Ok((0..offers.len()).any(|at| {
            let launch = &offers[at].launch;
            let of_launch = |place: &&PlaceFacts| {
                let lease = place.lease.as_ref().map(|lease| &lease.launch);
                lease.or(place.launch.launch_id.as_ref()) == Some(launch)
            };
            elaboration_of(&offers[at]) == Some(elaboration)
                && !closes.iter().any(|close| close.launch == *launch)
                && !own.iter().any(of_launch)
                && own
                    .iter()
                    .all(|place| moves_on(&offers, at, place, places, now))
        }))
    }

    /// Drops `place`, whose lease was replaced, where it stands here with its
    /// work not over, for `words`. Or why it was not dropped, as where its
    /// submission landed first: its work is merged, and the next decision
    /// reads that end.
    fn drop_older(
        &self,
        of: &str,
        place: &PlaceFacts,
        words: &str,
        decided: &mut OffersDecided,
    ) -> Result<(), String> {
        if place.ended.is_some() {
            return Ok(());
        }
        let held = self
            .held_here(of, &place.id)
            .map_err(|why| format!("a place whose lease was replaced was not dropped: {why}"))?;
        let Some(held) = held else {
            return Ok(());
        };
        let id = held.place.id.clone();
        let landed = || format!("the place {id}, whose lease was replaced, landed first");
        if landed_as(&held, &id).is_some() {
            return Err(landed());
        }
        if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
            return Ok(());
        }
        // The places on a base place's branch hold up no newer lease of it
        // and are not ended by it: each one's own lease decides about it, and
        // the drive grants that again only once the base place stands
        // (places-are-independent).
        let answer = self.give_up(&id, true, Act::Drop, (Over::Dropped, words), None);
        // A place in the making is dropped once it was made, so the newer
        // lease is not taken beside it.
        let makes = self.store.read(&id);
        if makes.is_some_and(|read| matches!(read.state.phase, Phase::Making { .. })) {
            return Err(format!(
                "the place {id}, whose lease was replaced, is still being made"
            ));
        }
        if let Some(why) = answer.refusal() {
            return Err(format!(
                "the place {id}, whose lease was replaced, was not dropped: {why}"
            ));
        }
        if matches!(&answer, Answer::Acted { tidy: Some(tidy), .. } if !tidy.landed.is_empty()) {
            return Err(landed());
        }
        self.log(&format!("dropped the place {id}: {words}"));
        decided.dropped.push(place.id.clone());
        Ok(())
    }

    /// Why the place `id` of the drive `of`, whose work is over, still stands
    /// at its location; none where it is tidied or not here.
    fn untidied(&self, of: &str, id: &str) -> Option<String> {
        let held = match self.held_here(of, id) {
            Ok(held) => held?,
            Err(why) => return Some(why),
        };
        let kept = match &held.phase {
            Phase::Tidied { .. } => return None,
            Phase::Over { kept, .. } => kept.as_ref(),
            _ => None,
        };
        let why = match kept {
            Some(Kept::Holds { holds }) => holds_words(holds),
            Some(Kept::Teardown { step, words }) => {
                format!("its teardown failed at {step}: {words}")
            }
            Some(Kept::Unreadable { reason }) => format!("it cannot be read: {reason}"),
            Some(Kept::AgentLive { identity }) => format!("its agent {identity} runs"),
            Some(Kept::SessionRuns { .. }) => "a process runs its conversation".into(),
            None => "it is not removed yet".into(),
        };
        Some(format!(
            "an earlier place of its work still stands at {}: {why}",
            held.place.location
        ))
    }

    /// Drops each place of this host's in the drive `of` that `places`, the
    /// store's, holds with no end and that works on `offer`'s launch or on
    /// one of `before`, the earlier tries of its work, of which another place
    /// landed, as the words `landed` say. One that the merge queue
    /// holds a submission of is settled first, so where it landed too it
    /// reads its own landing and ends by it. A place that
    /// cannot be read or dropped is said, and tried again at the next
    /// decision.
    fn drop_landed(
        &self,
        of: &str,
        offer: &OfferFacts,
        before: &[&OfferFacts],
        landed: &str,
        places: &[PlaceFacts],
        decided: &mut OffersDecided,
    ) {
        let mut left = |why: String| {
            let words = format!("a place of a launch that landed was not dropped: {why}");
            decided
                .left
                .push((offer.launch.clone(), offer.lease, words));
        };
        let working = places.iter().filter(|place| place.ended.is_none());
        for place in working.filter(|place| works_on(offer, before, place)) {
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
            match self.drop_for(&id, true, None, landed).refusal() {
                None => {
                    self.log(&format!("dropped the place {id}: {landed}"));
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
    /// does; one it refuses before then commits the place's `PlaceEnded`
    /// `refused` alone, so no lease stays held by no place and no later look
    /// takes it up again, and flume host says the refusal's
    /// words in one line. Each is answered with its words. Where the store
    /// cannot be read after a launch that failed, whether the place was
    /// launched is not known: nothing is refused, and the next decision
    /// reads it again. Nor is anything refused where the merge queue could
    /// not be read for the launch, which made nothing. It is why where the store, or this computer's own,
    /// cannot be read for the place.
    fn launch_taken(
        &self,
        of: &str,
        offer: &OfferFacts,
        place: &str,
        again: Again,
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
        let known = || {
            // A take that was refused before its launch has an end alone.
            let read = drive.place(place).and_then(|launched| {
                let ended = |event: &Event| matches!(event, Event::V10PlaceEnded(_));
                Ok(launched.is_some() || drive.events_of(place)?.iter().any(ended))
            });
            read.map_err(|why| {
                format!(
                    "flume's store {} cannot be read for the place {place}: {why}",
                    drive.id()
                )
            })
        };
        if known()? {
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
            .offered_launch(of, offer, Resolving::Taken(again))
            .and_then(|launch| {
                // A launch from a won take reads its base as a launch
                // does.
                let resolving = Resolving::Taken(again);
                let resolution = self.resolve_launch(&launch, None, None, None, None, resolving)?;
                Ok((launch, resolution))
            })
            .map_err(Unmade::from)
            .and_then(|(launch, mut resolution)| {
                resolution.held.trace = Some(TraceHeld {
                    trace: place.to_string(),
                    span: self.new_id(16),
                    from: self.host.now(),
                    ended: None,
                });
                Ok(self.make_resolved(&launch, resolution, Some(&lease))?)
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
            // Nothing was made, and the take stands for the next look.
            Err(Unmade {
                words,
                passes: true,
            }) => {
                let words = words.replace('\n', " ");
                decided.left.push((lease.launch, lease.number, words));
            }
            Err(Unmade { words, .. }) => {
                let known = match known() {
                    Ok(known) => known,
                    Err(why) => {
                        let words = format!("{words}; {why}").replace('\n', " ");
                        decided.left.push((lease.launch, lease.number, words));
                        return Ok(());
                    }
                };
                if !known {
                    if let Err(why) = self.registers_refused(of, offer, place) {
                        let words = format!("{words}; {why}").replace('\n', " ");
                        decided.left.push((lease.launch, lease.number, words));
                        return Ok(());
                    }
                    // A take whose end does not stand is not refused: a later
                    // look decides it again.
                    let refused = self.refused_take(offer, place, &lease, &words);
                    if let Err(why) = drive.commit(&[refused]) {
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
        if host.record_count(place)? > 0 {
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

    /// The end of a launch from the host's won take of `offer`, as the place
    /// `place` under `lease`, that flume refused with `words` before its
    /// `PlaceLaunched`. It made no place, so its end stands alone
    /// (a-places-end-reaches-the-cloud-as-an-event-in-flumes-store).
    pub(crate) fn refused_take(
        &self,
        offer: &OfferFacts,
        place: &str,
        lease: &LeaseFacts,
        words: &str,
    ) -> Event {
        let known = Known {
            repository: self.host.clone_of(&offer.offer.repository),
            home: self.host.login("HOME"),
            ..Known::default()
        };
        v10::PlaceEnded {
            at: rfc3339_of(self.host.now()).into(),
            cause: self.new_id(32).into(),
            landed_revision: None::<String>.into(),
            branch_head: None::<String>.into(),
            is_branch_kept: false.into(),
            had_nothing_to_land: false.into(),
            launch_id: Some(lease.launch.clone()).into(),
            lease_number: Some(lease.number).into(),
            outcome: v10::Ended::Refused,
            place_id: place.to_string().into(),
            reason: Some(v10::TextOrNoneInner {
                full_text_file: None::<String>.into(),
                text: clean(words, &known).words.into(),
            })
            .into(),
        }
        .into()
    }

    /// Why the place `held` starts no stage run and submits nothing now:
    /// the place's own launch names a lease, and the newest expiry that the
    /// store's offers give at the lease's number is at or before the host's
    /// clock; or the drive offers the launch at a newer lease, or its work as
    /// a later launch, which goes on from the place's branch, so the place
    /// lands nothing of it before it is dropped; or the place's state cannot
    /// be read for its lease, which is no leave to go on. None where it names none, where its lease
    /// is live, and where the store's offers cannot be read, as a
    /// command's engine's cannot, flume host alone reading them; a
    /// renewal at its number lets it go on. Its running agent goes on.
    /// flume host says once, for each expiry, that the place waits on its
    /// lease
    /// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing,
    /// a-lease-replaced-drops-its-old-place,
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
        let drive = self.drive_of(&held.place);
        let offer = drive.offer_of(&lease.launch).ok()??;
        // A place of an elaboration that took the newer lease goes on under
        // it, also before the next look at the offers says so.
        let first = offer.newest().and_then(NumberFacts::first_take);
        let own = first.is_some_and(|take| take.place == state.id);
        let lease = LeaseFacts {
            launch: lease.launch.clone(),
            number: if own { offer.lease } else { lease.number },
        };
        if self
            .replaced(drive.as_ref(), &offer, lease.number)
            .unwrap_or(false)
        {
            let words = format!(
                "the place {place} was launched from lease {} of the launch {}, which the drive offered again since: it starts and submits nothing more",
                lease.number, lease.launch
            );
            if self.lapses.first(&state.id, &words) {
                self.log(&words);
            }
            return Some(words);
        }
        let expiry = offer.expires_at(lease.number)?.to_string();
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

    /// Whether `drive` offers the launch of `offer` at a newer lease than
    /// `number`, or its planned work as a later launch; or why its offers
    /// cannot be read.
    pub(crate) fn replaced(
        &self,
        drive: &dyn DriveStore,
        offer: &OfferFacts,
        number: i64,
    ) -> Result<bool, String> {
        if offer.lease > number {
            return Ok(true);
        }
        if offer.offer.planned_work.is_none() {
            return Ok(false);
        }
        let offers = drive.offers()?.into_iter();
        let mut later = offers.skip_while(|of| of.launch != offer.launch);
        Ok(later.any(|of| of.tries_the_work_of(offer)))
    }

    /// The launch that `offer` gives in the drive `of`: in the host's one
    /// clone of its repository, by its address, on its base or the
    /// clone's default branch, with its kind, name, brief, stream,
    /// priority, intent, held submission and parameters, which flume hands
    /// on unread, and no recipient
    /// (a-launch-carries-parameters-that-flume-never-reads,
    /// flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
    /// A kind named with its source that the host's settings do not take is
    /// refused before the clone is looked for.
    /// No clone there is the lack `repository`. No base that the clone gives
    /// is `blocked`, and so is a saved commit that the offer names, since
    /// flume fetches none yet: the launch goes on from it on another host, and is
    /// never begun anew here in silence
    /// (a-launch-granted-again-starts-from-its-base). A decision, `resolving` [`Resolving::Offered`], reads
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
        self.takes_named(&offered.kind)?;
        let folder = self.host.clone_of(&offered.repository).ok_or_else(|| {
            Lack::Repository.of(format!(
                "this host keeps no clone of {} under the root of its clones",
                offered.repository
            ))
        })?;
        if let Some(saved) = &offered.saved {
            return Err(Cause::Saved.of(format!(
                "the offer names the saved commit {} of the launch {}, lease {}, to go on from, and the flume of this host cannot fetch a saved commit",
                saved.head, saved.launch, saved.lease
            )));
        }
        let base = match &offered.base {
            Some(base) => base.clone(),
            // A decision is a read, and records nothing: it decides at a
            // branch the copy names (flumes-reads-start-no-git-process).
            None if resolving.decides() => {
                self.decided_branch(&folder).map_err(|reason| {
                    Cause::Base.of(format!(
                        "the clone of {} at {folder} names no branch, and the offer names no base: {reason}",
                        offered.repository
                    ))
                })?
            }
            None => self
                .launch_default_branch(&folder)
                .map_err(|unmade| Lacking {
                    passes: unmade.passes,
                    ..Cause::Base.of(format!(
                        "the clone of {} at {folder} names no default branch, and the offer names no base: {}",
                        offered.repository, unmade.words
                    ))
                })?,
        };
        if offered.hold_submission {
            return Err(Cause::Hold.of(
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
            params: offered.parameters.clone(),
            drive: Some(of.to_string()),
            id: Some(offer.launch.clone()),
            elaboration: offered.elaboration.clone(),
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
    fn offer_resolves(&self, of: &str, offer: &OfferFacts, again: Again) -> Result<(), Lacking> {
        let resolving = Resolving::Offered(again);
        let launch = self.offered_launch(of, offer, resolving)?;
        let resolution = self.resolve_launch(&launch, None, None, None, None, resolving)?;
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
    /// A kind with no agent waits for no agent's room and takes none
    /// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
    fn room_lacking(&self, place: &PlaceRecord) -> Option<Lacking> {
        if runs_no_agent(&place.kind) {
            return None;
        }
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
            // stage's conversation, a source of its context, its drive's live
            // controls nor its turn.
            other @ (RoomWanted::Conversation { .. }
            | RoomWanted::Context { .. }
            | RoomWanted::ControlsUnread { .. }
            | RoomWanted::Turn { .. }) => other.words(),
        };
        Some(Lack::Room.of(words))
    }
}

#[cfg(test)]
#[path = "tests/offers.rs"]
mod tests;
