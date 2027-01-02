//! The drive store seam. flume keeps one store for each drive that its
//! host serves (each-tool-keeps-its-own-store-for-each-drive). The seam
//! passes flume's events, and the places that the events make, as
//! flume-events gives them. It names no tool.

use std::collections::BTreeSet;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::Seconds;

pub use flume_events::host as host_store;
pub use flume_events::{
    as_seen, close_requests_of, launch_declined_event, lease_taken_event, member_messages_of,
    merge_cancel_requested_event, merge_requested_event, name_of, unanswered_of, unclassed, v1,
    v10, v2, v3, v4, v5, v7, v8, v9, AmendedClaim, Amendment, AnswerFacts, Answers, AskedBackFacts,
    CloseFacts, CloseRequestFacts, ControlActFacts, ControlAnswerFacts, ControlFacts, Controls,
    DeclineFacts, EndedFacts, Event, HoldFacts, LaunchFacts, LeaseFacts, MemberMessageAnswerFacts,
    MemberMessageFacts, MergeRequestFacts, MergeRequests, MergeStatusFacts, MergeStatusWord,
    MoveAnswerFacts, MoveFacts, NumberFacts, OfferFacts, OfferedFacts, Offers, PlaceFacts, Places,
    QuestionFacts, QuestionSet, RoomWaitFacts, RunEndFacts, RunFacts, Runs, SaidFacts, SignedFacts,
    StageFacts, TakeFacts, UnreadFacts, DECLINES, DELIVERIES, MERGES, NAMES, VERSIONS,
};

/// The delivery events that a computer's own copy of a store committed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommittedDeliveries {
    /// In their order, each with its number.
    pub events: Vec<weir_delivery::Numbered>,
    /// The number up to which the store's order is settled. An event past it
    /// waits for the cloud, and gets a higher number where the cloud puts
    /// another computer's events before it. So no reader keeps the number of
    /// such an event (a-reader-keeps-its-own-position).
    pub settled: u64,
}

/// The drive store seam. Like the store seam, it belongs to the host and to
/// no repository. Every host binds one profile, and only flume host opens it
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait DriveStore: Send + Sync {
    /// The store's id, `<store>_<drive>`. A host that is not attached has
    /// the id `flume_local`.
    fn id(&self) -> &str;

    /// Each place that the store's events make, in order of id. It answers
    /// why when the store cannot be read. The store keeps a place from its
    /// launch on.
    fn places(&self) -> Result<Vec<PlaceFacts>, String>;

    /// Each place whose id is one of `ids`, as `places` gives it, in order
    /// of id. A place that the store does not hold is not among them. It
    /// answers why when the store cannot be read. A store reads those
    /// places alone where it can, since it keeps every place that ended. A
    /// store that wraps another forwards it.
    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String>;

    /// The place whose id is `id`, as `places` gives it. It is none when the
    /// store does not hold the place. It answers why when the store cannot
    /// be read.
    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String>;

    /// Every event of the place whose id is `place` that a place's state is
    /// built from, in the store's order
    /// (each-place-is-a-state-machine-built-from-its-events). It answers why
    /// when the store cannot be read. flume host alone decides a place, so by
    /// default, and for the socket's client, it refuses, naming the store.
    fn events_of(&self, place: &str) -> Result<Vec<Event>, String> {
        Err(format!(
            "the store {} gives no events of the place {place}: flume host alone reads them",
            self.id()
        ))
    }

    /// How many events [`DriveStore::events_of`] gives of the place whose id
    /// is `place`, which only grows, so a reader that kept what it built from
    /// so many takes them again only where the count moved. A store that can
    /// count without a copy of them does, and one that wraps another forwards
    /// it. It answers why when the store cannot be read.
    fn event_count(&self, place: &str) -> Result<u64, String> {
        Ok(self.events_of(place)?.len() as u64)
    }

    /// Each move that the store holds with no answer, in order of id. It
    /// answers why when the store cannot be read
    /// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
    fn unanswered(&self) -> Result<Vec<MoveFacts>, String>;

    /// Each live control that the store holds, in the store's settled
    /// order, each with its id, its act and its time, and each host's answer
    /// of it, as [`Controls`] folds them. It answers why when the store
    /// cannot be read (a-live-control-is-the-clouds-on-every-host,
    /// flume-host-does-each-live-control-and-each-host-answers-it).
    fn controls(&self) -> Result<Vec<ControlFacts>, String>;

    /// Each request to merge that the store holds, by its launch and
    /// number, in the order of its first event, as [`MergeRequests`] folds
    /// them: the commit and the time of the request that stands, whether
    /// it is canceled, whether it is open, and each status of it. A request
    /// and a cancel count only once the store's order has settled them, so
    /// a host never acts on one that the cloud may still refuse, and a
    /// status counts at once. It answers why when the store cannot be read.
    /// A store that wraps another forwards it
    /// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
    fn merge_requests(&self) -> Result<Vec<MergeRequestFacts>, String>;

    /// The first request to close an elaboration of each launch, in the
    /// store's settled order, so a host acts on none that the cloud may still
    /// refuse. It answers why when the store cannot be read. A store that
    /// wraps another forwards it. flume host alone does them, so by default,
    /// and for the socket's client, it refuses, naming the store
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    fn close_requests(&self) -> Result<Vec<CloseRequestFacts>, String> {
        Err(format!(
            "the store {} gives no requests to close: flume host alone reads them",
            self.id()
        ))
    }

    /// Each message that a member sent to an agent of an elaboration, in the
    /// store's settled order, with flume's first answer to it, one of the
    /// host's own that the cloud has not confirmed among them. By default it
    /// refuses as [`DriveStore::close_requests`] does
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    fn member_messages(&self) -> Result<Vec<MemberMessageFacts>, String> {
        Err(format!(
            "the store {} gives no member's messages: flume host alone reads them",
            self.id()
        ))
    }

    /// The events of version 4, a delivery's, that the host's own copy of
    /// the store committed after the number `after`, in the order in which
    /// it committed them, each read through weir-delivery's JSON with its
    /// number, the numbers rising. Those that the cloud has not confirmed
    /// are among them, so an end reaches its recipient with the cloud away
    /// (a-reader-keeps-its-own-position,
    /// a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed).
    /// No event of another version, and none that another host's copy
    /// committed, is among them. It answers why when the store cannot be
    /// read. A store that wraps another forwards it, and the socket's
    /// client asks flume host for it (each-command-of-flume-asks-flume-host).
    fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String>;

    /// The events of [`LAUNCH_AND_END_EVENTS`], a place's launch and its
    /// end, that the store's settled order holds after the number `after`,
    /// each with its number in that order, the numbers rising
    /// (a-reader-keeps-its-own-position). They are of every writer that the
    /// store's sync brought, and none of the host's own that waits for the
    /// cloud to confirm it, so a reader's position never passes an event
    /// that a rebase puts before it. It answers why when the store cannot be
    /// read. A store that wraps another forwards it, and the socket's client
    /// asks flume host for it (each-command-of-flume-asks-flume-host).
    fn launches(&self, after: u64) -> Result<Vec<NumberedEvent>, String>;

    /// Each launch that the store's settled events offer, as
    /// [`Offers`] folds `v1.LaunchOffered`, `v7.LaunchOffered`,
    /// `v9.LaunchOffered`, `v10.LaunchOffered`, `v1.LeaseTaken`,
    /// `v5.LaunchDeclined` and `v10.LaunchDeclined` in the store's settled
    /// order: its newest offer's facts, its newest lease's number and the newest expiry
    /// offered at each number, each take of each lease in that order with
    /// its place, host and time, and each decline with its host, reason,
    /// words and time. The events are of every writer that the store's
    /// sync brought, planning's and each host's as well as the host's own,
    /// and none of the host's that waits for the cloud to confirm it, so
    /// every host of the drive reads one order of takes
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it,
    /// one-host-at-a-time-holds-a-launchs-numbered-lease,
    /// a-reader-keeps-its-own-position). It answers why when the store
    /// cannot be read. A store that wraps another forwards it. flume host
    /// alone decides offers, so by default, and for the socket's client,
    /// it refuses, naming the store.
    fn offers(&self) -> Result<Vec<OfferFacts>, String> {
        Err(format!(
            "the store {} gives no offers: flume host alone reads a drive's offers",
            self.id()
        ))
    }

    /// What [`DriveStore::offers`] gives of the launch `launch` alone, none
    /// where no settled event offers it. A store that finds a launch's events
    /// by its id reads no other's, so what one place's lease costs does not
    /// grow with the launches beside it. A store that wraps another forwards
    /// it.
    fn offer_of(&self, launch: &str) -> Result<Option<OfferFacts>, String> {
        let mut offers = self.offers()?.into_iter();
        Ok(offers.find(|offer| offer.launch == launch))
    }

    /// Each offer, take and decline of the settled order that does not read,
    /// as one that its version's schema refuses, and that no later offer of
    /// its launch stands in for. [`DriveStore::offers`] passes over it, so one
    /// such event holds up no other launch. A store that wraps another
    /// forwards it. A store that takes only events that read has none, the
    /// default.
    fn unread_offers(&self) -> Result<Vec<UnreadFacts>, String> {
        Ok(vec![])
    }

    /// Commits `events` in order, all or none. The guards against a
    /// repeated commit ([`Places::admit`], for the answers of live controls
    /// [`Controls::admit`], and for the statuses of requests to merge
    /// [`MergeRequests::admit`]) choose which events the store takes. It
    /// answers how many events the store took
    /// (every-act-of-flume-is-safe-to-repeat). When the store refuses, it
    /// answers why. The answer names the place whose launch, end or run the
    /// store refuses, or the run whose end it refuses.
    fn commit(&self, events: &[Event]) -> Result<u64, String>;

    /// Whether the store's commit takes events of version `version` of
    /// flume's store. A store speaks each version that flume-events gives,
    /// those of the pinned published set, and no other, unless a test
    /// opened it speaking fewer
    /// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
    /// a-tool-builds-each-schema-only-from-its-pinned-set). A store that
    /// wraps another forwards it.
    fn speaks(&self, version: u32) -> bool {
        flume_events::VERSIONS.contains(&version)
    }

    /// The store's sync, read at the ask with no call to the network: none
    /// where the store has no backend, or the cloud's, with whether its
    /// socket is open, how many of its events wait to go, its last error
    /// and the cloud's refusal of its token. It answers why when the store
    /// cannot give its sync. Each store answers on its own, so a store that
    /// wraps another forwards it.
    fn sync(&self) -> Result<StoreSync, String>;
}

/// The computer's own store of what is so on it alone, such as a path, a
/// pane or a process. Nothing of it leaves the computer
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub trait HostRecords: Send + Sync {
    /// The id of each place that this computer holds, in order.
    fn registered(&self) -> Result<Vec<String>, String>;

    /// The id of the place that this computer holds at `path`.
    fn registered_at(&self, path: &str) -> Result<Option<String>, String>;

    /// Every event of the place whose id is `place`, in the store's order.
    fn records_of(&self, place: &str) -> Result<Vec<flume_events::host::Event>, String>;

    /// How many events [`HostRecords::records_of`] gives of the place whose id
    /// is `place`, which only grows. A store that can count without a copy of
    /// them does, and one that wraps another forwards it.
    fn record_count(&self, place: &str) -> Result<u64, String> {
        Ok(self.records_of(place)?.len() as u64)
    }

    /// Each event of no place whose number is past `after`, with its number,
    /// in the store's order. The numbers only grow. A reader keeps the last
    /// number while the store is open, as its mark there alone.
    fn own_records(&self, after: u64) -> Result<Vec<(u64, flume_events::host::Event)>, String>;

    /// Commits `events` in order, all or none.
    fn record(&self, events: &[flume_events::host::Event]) -> Result<(), String>;
}

/// The computer's own store where it is not open: each call answers why.
pub struct NoHostRecords(pub String);

impl HostRecords for NoHostRecords {
    fn registered(&self) -> Result<Vec<String>, String> {
        Err(self.0.clone())
    }

    fn registered_at(&self, _: &str) -> Result<Option<String>, String> {
        Err(self.0.clone())
    }

    fn records_of(&self, _: &str) -> Result<Vec<flume_events::host::Event>, String> {
        Err(self.0.clone())
    }

    fn own_records(&self, _: u64) -> Result<Vec<(u64, flume_events::host::Event)>, String> {
        Err(self.0.clone())
    }

    fn record(&self, _: &[flume_events::host::Event]) -> Result<(), String> {
        Err(self.0.clone())
    }
}

/// The names of the events that [`DriveStore::launches`] gives: a place's
/// launch and its end. A place that flume makes is launched and ended in
/// version 10. An offer refused before its place is made has a launch of
/// version 3 and an end of version 10, and a store's log can also hold
/// launches and ends of version 1
/// (a-places-launch-and-end-are-facts-of-flumes-store-alone).
pub const LAUNCH_AND_END_EVENTS: [&str; 5] = [
    name_of::<v1::PlaceLaunched>(),
    name_of::<v3::PlaceLaunched>(),
    name_of::<v10::PlaceLaunched>(),
    name_of::<v1::PlaceEnded>(),
    name_of::<v10::PlaceEnded>(),
];

/// One event of flume's store with its number in the store's settled
/// order, which a reader saves as its position
/// (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberedEvent {
    pub number: u64,
    pub event: Event,
}

/// The delivery event that `event` holds, read through weir-delivery's
/// JSON from its arguments: none for an event of another version than
/// [`DELIVERIES`], version 9's four events of a delivery among them, which
/// flume does not take yet, and why where weir refuses it
/// (weir-delivery-alone-spells-a-deliverys-records).
pub fn delivery_of(event: &Event) -> Option<Result<weir_delivery::Event, String>> {
    (event.version() == DELIVERIES).then(|| {
        weir_delivery::json::read(&event.args().to_string())
            .map_err(|refused| format!("the event {} {refused}", event.name()))
    })
}

/// The event of version [`DELIVERIES`] of flume's store that holds
/// `event`, `v4.<Name>`, its arguments as weir-delivery's JSON spells
/// them; why where the store's schema refuses them
/// (weir-delivery-alone-spells-a-deliverys-records).
pub fn event_of_delivery(event: &weir_delivery::Event) -> Result<Event, String> {
    let name = format!("v{DELIVERIES}.{}", event.name());
    let args: serde_json::Value = serde_json::from_str(&weir_delivery::json::write(event))
        .map_err(|error| format!("weir's {name} is no JSON: {error}"))?;
    Event::read(&name, args).map_err(|refused| refused.to_string())
}

/// The stores of the drives that the host serves, beside the drive store
/// seam. It gives the store of each drive by the drive's id
/// (each-tool-keeps-its-own-store-for-each-drive). The core reads and
/// commits a place through the store of the place's drive
/// (a-places-drive-is-the-one-its-launch-names). It names no tool.
pub trait DriveStores: Send + Sync {
    /// Whether each write of a place is held against the state that the
    /// place's events alone give, as the fakes ask.
    fn proves(&self) -> bool {
        false
    }

    /// The store of the drive `drive`, `flume_<drive>`. When no store is
    /// open for the drive, it gives a store that refuses each read and
    /// commit. Each refusal names the drive and why. `store(HOST_STORE)`
    /// gives flume's store of the host, `flume_host`, which belongs to no
    /// drive ([`crate::HOST_STORE`];
    /// a-hosts-own-bookkeeping-stays-apart-from-every-drive). A store that
    /// can be read is the same `Arc` at each call until it is opened again,
    /// and another from then on, since a reader keeps its position in one
    /// opening of a store (a-reader-keeps-its-own-position).
    fn store(&self, drive: &str) -> Arc<dyn DriveStore>;

    /// The computer's own records, in its store `flume_host`. flume host
    /// alone holds that store, so by default each call of them is refused.
    fn host_records(&self) -> Arc<dyn HostRecords> {
        Arc::new(NoHostRecords(
            "flume host alone reads this computer's own store".into(),
        ))
    }

    /// Each drive whose store is open, in order of id. It never answers
    /// `host`, since the store of the host is no drive's
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive). It answers
    /// why when the drives cannot be read.
    fn drives(&self) -> Result<Vec<String>, String>;
}

/// A drive store's sync, read at the ask with no call to the network: none,
/// where the store has no backend and nothing of it leaves the host, or the
/// cloud's (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
/// Its JSON is `{"backend": "none"}`, or `{"backend": "cloud"}` with each
/// part of [`CloudSync`] beside it. No part of a token is in it
/// (no-record-of-weirs-holds-a-secret).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case")]
pub enum StoreSync {
    /// The store has no backend, and nothing of it leaves the host.
    #[serde(rename = "none")]
    NoBackend,
    /// The store syncs with its object in the cloud.
    Cloud(CloudSync),
}

/// The sync of a store whose backend is the cloud. `last_error` and
/// `token_refusal` are written as null where there is none, so each part is
/// in every cloud sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSync {
    /// Whether the sync's socket to the cloud is open. False once the
    /// store's shut has begun.
    pub connected: bool,
    /// How many of the store's events wait on the host for the cloud to
    /// confirm them.
    pub waiting: u64,
    /// The sync's last failure, of a token ask, a connection, a push or a
    /// pull. A later failure replaces it, and nothing else clears it while
    /// the store is open, so one older than a sync that connects and holds
    /// nothing back is past.
    pub last_error: Option<SyncFailure>,
    /// The cloud's refusal of the sync's token, in its words, which stops
    /// the sync's asks for a token for a while
    /// (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
    pub token_refusal: Option<String>,
}

/// One failure of a store's sync: its words, and when it happened by the
/// host's clock, written as RFC 3339's in UTC, `Z`, the seconds whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFailure {
    pub words: String,
    #[serde(with = "crate::host::rfc3339")]
    pub at: Seconds,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A store that gives only what every store must.
    struct Bare;

    impl DriveStore for Bare {
        fn id(&self) -> &str {
            "flume_drv-a"
        }
        fn places(&self) -> Result<Vec<PlaceFacts>, String> {
            Ok(vec![])
        }
        fn places_of(&self, _ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
            Ok(vec![])
        }
        fn place(&self, _id: &str) -> Result<Option<PlaceFacts>, String> {
            Ok(None)
        }
        fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
            Ok(vec![])
        }
        fn controls(&self) -> Result<Vec<ControlFacts>, String> {
            Ok(vec![])
        }
        fn merge_requests(&self) -> Result<Vec<MergeRequestFacts>, String> {
            Ok(vec![])
        }
        fn deliveries(&self, _after: u64) -> Result<CommittedDeliveries, String> {
            Ok(CommittedDeliveries::default())
        }
        fn launches(&self, _after: u64) -> Result<Vec<NumberedEvent>, String> {
            Ok(vec![])
        }
        fn commit(&self, _events: &[Event]) -> Result<u64, String> {
            Ok(0)
        }
        fn sync(&self) -> Result<StoreSync, String> {
            Ok(StoreSync::NoBackend)
        }
    }

    /// seam-contracts' "The launch and end events held to the definition":
    /// a place's launch and its end of each version that flume writes or a
    /// log can hold, and the check of them as read answers nothing, version
    /// 9's launch and end passed over, which flume does not write
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn the_launch_and_end_events_are_held_to_the_definition() {
        assert_eq!(
            LAUNCH_AND_END_EVENTS,
            [
                "v1.PlaceLaunched",
                "v3.PlaceLaunched",
                "v10.PlaceLaunched",
                "v1.PlaceEnded",
                "v10.PlaceEnded",
            ]
        );
        assert_eq!(
            unclassed(
                &LAUNCH_AND_END_EVENTS,
                &["v9.PlaceLaunched", "v9.PlaceEnded"]
            ),
            Vec::<&str>::new()
        );
    }

    /// A store that gives no offers of its own refuses them, naming the
    /// store and that flume host alone reads them.
    #[test]
    fn a_store_gives_no_offers_by_default() {
        let refused = Bare.offers().expect_err("no offers by default");
        assert!(refused.contains("flume_drv-a"), "{refused}");
        assert!(refused.contains("flume host alone"), "{refused}");
    }

    /// Each form of a store's sync, written to its JSON and read back.
    #[test]
    fn a_stores_sync_reads_in_its_json_form() {
        let at = crate::rfc3339_read("2026-12-07T10:00:00Z").expect("a time");
        let forms = [
            (StoreSync::NoBackend, json!({"backend": "none"})),
            (
                StoreSync::Cloud(CloudSync {
                    connected: false,
                    waiting: 2,
                    last_error: Some(SyncFailure {
                        words: "the cloud refused the push".into(),
                        at,
                    }),
                    token_refusal: Some("the store is not the host's".into()),
                }),
                json!({
                    "backend": "cloud",
                    "connected": false,
                    "waiting": 2,
                    "last_error": {
                        "words": "the cloud refused the push",
                        "at": "2026-12-07T10:00:00Z",
                    },
                    "token_refusal": "the store is not the host's",
                }),
            ),
            (
                StoreSync::Cloud(CloudSync {
                    connected: true,
                    waiting: 0,
                    last_error: None,
                    token_refusal: None,
                }),
                json!({
                    "backend": "cloud",
                    "connected": true,
                    "waiting": 0,
                    "last_error": null,
                    "token_refusal": null,
                }),
            ),
        ];
        for (sync, form) in forms {
            let written = serde_json::to_value(&sync).expect("written");
            assert_eq!(written, form, "{sync:?}");
            let back: StoreSync = serde_json::from_value(form).expect("read back");
            assert_eq!(back, sync);
        }
    }
}
