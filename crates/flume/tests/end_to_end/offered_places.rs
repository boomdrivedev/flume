//! An offer's whole way over the stores that flume host opens: the drive's
//! offer is written to the store of the drive and read back from its log, and
//! flume decides it, takes it and makes its place and its branch, from which
//! the next try goes on.

use crate::real_stores::RealStores;
use flume::profiles::OpenDrive;
use flume_conformance::engine::world::{
    launch, launched, Offer, World, HOST_ID, OFFERED_DRIVE, REPOSITORY,
};
use flume_seams::{DriveStore, Launch, Phase, PlaceId, Revision, Seconds};
use std::sync::Arc;
use weir_resident::kit::{self, Setup};

const BRANCH: &str = "fix/store-drives";
const OTHER_DRIVE: &str = "drv-other";

/// Runs `test` over the open stores: that of the offered drive, which the
/// host's attachment names, and that of another drive.
fn over_the_stores(test: impl FnOnce(&Offered) + Send + 'static) {
    kit::run(Setup::default(), move |kit| async move {
        let real = RealStores::open(&kit).await;
        let offers = Offered {
            drive: real.of_drive(&kit, OFFERED_DRIVE).await,
            other: real.of_drive(&kit, OTHER_DRIVE).await,
            real,
        };
        let world = &offers.real.world;
        world
            .host
            .set_attached_drives(&[OFFERED_DRIVE, OTHER_DRIVE]);
        world.keep_clone();
        kit.tasks().core(move |_| test(&offers)).await;
    });
}

struct Offered {
    real: RealStores,
    drive: Arc<OpenDrive>,
    other: Arc<OpenDrive>,
}

/// What five looks at a drive's offers made of them.
#[derive(Debug, Default)]
struct Looked {
    taken: usize,
    launched: Vec<String>,
    refused: Vec<(String, String)>,
    dropped: usize,
}

impl Offered {
    fn half_an_hour(&self) -> Seconds {
        flume_seams::Host::now(&*self.real.world.host) + 30 * 60
    }

    /// The offer in version 9 of the planned work `work`, as `launch`.
    fn try_of(&self, launch: &str, work: &str) -> Offer {
        Offer {
            work: Some(work.into()),
            ..Offer::new(launch, 1, self.half_an_hour())
        }
    }

    /// `offer` in the offered drive's store.
    fn bring(&self, offer: &Offer) {
        assert_eq!(self.drive.commit(&[offer.event()]), Ok(1), "the offer");
    }

    fn look_at(&self, drive: &str) -> Looked {
        let mut looked = Looked::default();
        for _ in 0..5 {
            let decided = self.real.engine().decide_offers(drive, HOST_ID);
            let decided = decided.expect("the offers are read");
            looked.taken += decided.taken.len();
            looked.launched.extend(decided.launched);
            looked.refused.extend(decided.refused);
            looked.dropped += decided.dropped.len();
        }
        looked
    }

    fn look(&self) -> Looked {
        self.look_at(OFFERED_DRIVE)
    }

    /// Drops the fix `store-drives` with one commit on its branch, which
    /// flume keeps, while flume host keeps its watch: that commit.
    fn kept(&self) -> Revision {
        let head = self.real.world.commit(BRANCH, &["mend.rs"]);
        self.real.engine().look(60).expect("the watch");
        let dropped = self.real.engine().drop_place(&fix(), true);
        assert_eq!(dropped.refusal(), None, "{dropped:?}");
        head
    }

    fn head(&self, branch: &str) -> Option<Revision> {
        self.real.world.git.branch_head(REPOSITORY, branch)
    }

    /// The launch that the place of the fix `store-drives` is of and the
    /// commit that it took up, by its events alone.
    fn stands(&self) -> (Option<String>, Option<Revision>) {
        let held = self.real.restarted().held(&fix()).expect("the place").state;
        assert_eq!(held.phase, Phase::Live);
        (held.place.launch_id, held.place.take_up)
    }

    /// The words of each decline of the launch `launch`, with its lack.
    fn declines(&self, launch: &str) -> Vec<(String, String)> {
        let offer = self.drive.offer_of(launch).expect("the offers are read");
        let leases = offer.expect("the launch's offer").leases.into_iter();
        let declines = leases.flat_map(|lease| lease.declines);
        declines.map(|of| (of.lack, of.words)).collect()
    }
}

fn fix() -> PlaceId {
    World::id("fix", "store-drives")
}

/// launch-offers' "An offer's whole way through the stores": the place of an
/// offer in version 9, and the next try of its work, which goes on from the
/// branch that the first one left, dropped or past its lease.
#[test]
fn a_next_try_goes_on_from_the_branch_of_an_offer_in_the_store() {
    for dropped in [true, false] {
        over_the_stores(move |offers| {
            offers.bring(&offers.try_of("launch-a", "work-1"));
            let looked = offers.look();
            assert_eq!((looked.taken, looked.launched.len()), (1, 1), "{looked:?}");
            assert_eq!(offers.stands(), (Some("launch-a".into()), None));
            let place = offers.drive.place(&looked.launched[0]);
            let place = place.expect("the store is read").expect("its launch");
            assert_eq!(place.launch.branch, BRANCH);
            let lease = place.lease.expect("its lease");
            assert_eq!((lease.launch.as_str(), lease.number), ("launch-a", 1));
            // Its agent is quiet once it committed, so a settle delivers.
            offers.real.engine().settle(Some(&fix()));

            let head = match dropped {
                true => offers.kept(),
                false => offers.real.world.commit(BRANCH, &["mend.rs"]),
            };
            offers.real.world.host.advance(60 * 60);
            offers.bring(&offers.try_of("launch-b", "work-1"));
            let looked = offers.look();
            assert_eq!((looked.taken, looked.launched.len()), (1, 1), "{looked:?}");
            assert_eq!(looked.dropped, usize::from(!dropped), "{looked:?}");
            let stands = (Some("launch-b".into()), Some(head.clone()));
            assert_eq!(offers.stands(), stands);
            assert_eq!(offers.head(BRANCH), Some(head));
            assert_eq!(offers.declines("launch-b"), []);
        });
    }
}

/// launch-offers' "A branch of other work in the stores": one of the same
/// drive moves aside with its commit, and one of another drive's work is left
/// and the offer declined.
#[test]
fn a_branch_of_other_work_is_told_by_the_stores() {
    for others in [false, true] {
        over_the_stores(move |offers| {
            let first = offers.try_of("launch-a", "work-1");
            let (store, drive) = match others {
                true => (&offers.other, OTHER_DRIVE),
                false => (&offers.drive, OFFERED_DRIVE),
            };
            assert_eq!(store.commit(&[first.event()]), Ok(1));
            let looked = offers.look_at(drive);
            assert_eq!(looked.launched.len(), 1, "{looked:?}");
            let head = offers.kept();

            offers.real.world.host.advance(60);
            offers.bring(&offers.try_of("launch-b", "work-2"));
            let looked = offers.look();
            let aside = offers.head(&format!("{BRANCH}--launch-a-1"));
            let declines = offers.declines("launch-b");
            if others {
                assert_eq!((looked.taken, aside), (0, None), "{looked:?}");
                assert_eq!(offers.head(BRANCH), Some(head.clone()));
                let [(lack, words)] = &declines[..] else {
                    panic!("not declined once: {declines:?}");
                };
                assert_eq!(lack, "repository");
                assert!(words.contains(BRANCH) && words.contains(&head.0), "{words}");
            } else {
                assert_eq!(looked.launched.len(), 1, "{looked:?} {declines:?}");
                assert_eq!(aside, Some(head));
                assert_eq!(offers.stands(), (Some("launch-b".into()), None));
            }
        });
    }
}

/// launch-offers' "A refused retry in the stores": a try whose branch a person
/// took up by hand is taken, ends refused once and is not tried again.
#[test]
fn a_refused_retry_ends_once_in_the_store() {
    over_the_stores(|offers| {
        offers.bring(&offers.try_of("launch-a", "work-1"));
        assert_eq!(offers.look().launched.len(), 1);
        let first = offers.kept();
        let world = &offers.real.world;
        world.host.advance(60);
        let by_hand = Launch {
            take_up: Some(first),
            ..launch("fix", "store-drives", Some("x"))
        };
        launched(&offers.real.engine().launch(&by_hand)).expect("the launch by hand");
        let head = offers.kept();

        world.host.advance(60);
        offers.bring(&offers.try_of("launch-b", "work-1"));
        let looked = offers.look();
        assert_eq!((looked.taken, looked.launched.len()), (1, 0), "{looked:?}");
        let [(place, words)] = &looked.refused[..] else {
            panic!("not refused once: {looked:?}");
        };
        assert!(words.contains(BRANCH) && words.contains(&head.0), "{words}");
        let events = offers.drive.events_of(place).expect("the place's events");
        let ends: Vec<_> = events.iter().filter_map(|event| event.end()).collect();
        assert_eq!(ends.len(), 1, "{ends:?}");
        assert_eq!(ends[0].outcome, "refused");

        // Also by a flume host that remembers nothing.
        let again = offers.real.restarted();
        let again = again.decide_offers(OFFERED_DRIVE, HOST_ID);
        let again = again.expect("the offers are read");
        assert_eq!(
            (again.taken.len(), again.refused.len()),
            (0, 0),
            "{again:?}"
        );
        assert_eq!(offers.head(BRANCH), Some(head));
        assert_eq!(offers.declines("launch-b"), []);
    });
}

/// launch-offers' "A renewal in a newer form": an offer in version 7 and a
/// second one of the same launch at the same number in version 9, written once
/// its place runs or between its take and its launch, are one offer. The next
/// try knows the work by the renewal.
#[test]
fn a_renewal_in_version_9_starts_no_other_place() {
    for runs in [true, false] {
        over_the_stores(move |offers| {
            let world = &offers.real.world;
            offers.bring(&Offer {
                parameters: Some(serde_json::Value::Null),
                ..Offer::new("launch-a", 1, offers.half_an_hour())
            });
            let first = offers.real.engine().decide_offers(OFFERED_DRIVE, HOST_ID);
            assert_eq!(first.expect("the offers are read").taken.len(), 1);
            if runs {
                assert_eq!(offers.look().launched.len(), 1);
            }
            world.host.advance(20 * 60);
            offers.bring(&offers.try_of("launch-a", "work-1"));
            let looked = offers.look();
            assert_eq!((looked.taken, looked.dropped), (0, 0), "{looked:?}");
            assert_eq!(looked.launched.len(), usize::from(!runs), "{looked:?}");

            // Past the expiry that version 7 gave, the lease is live.
            world.host.advance(20 * 60);
            offers.real.engine().settle(Some(&fix()));
            let logged = world.host.logged.calls();
            let lapsed = logged.iter().find(|line| line.contains("which expired at"));
            assert_eq!(lapsed, None);
            assert_eq!(offers.stands(), (Some("launch-a".into()), None));

            let head = offers.kept();
            offers.bring(&offers.try_of("launch-b", "work-1"));
            assert_eq!(offers.look().launched.len(), 1);
            assert_eq!(offers.stands(), (Some("launch-b".into()), Some(head)));
        });
    }
}
