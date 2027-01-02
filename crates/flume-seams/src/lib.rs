//! The eleven seams, the drive store, the host's fetcher and the host's
//! inbox among them, one trait each, the claims of the hand-overs in flight and the claim store
//! beside them, and the submitter that flume host is for each place;
//! the types they pass; and beside them git's history, the host's facts and the
//! telemetry that the core hands its signals to. A profile depends on
//! this crate alone, so it implements its interface and nothing of the
//! core (a-profile-implements-its-seams-interface-and-nothing-of-the-core).
//! No type or trait here names a tool (code-outside-a-profile-names-no-tool).

mod agent;
mod change;
mod claim_store;
mod claims;
mod contents;
pub mod doors;
mod drive;
mod fetcher;
mod halted;
mod held;
mod history;
pub mod homes;
mod host;
// The host's inbox, named through its module, `inbox::Inbox` and
// `inbox::Kept`: the merge queue's `Inbox` and a place's `Kept` hold those
// names at the crate's root.
pub mod inbox;
mod kinds;
mod launch;
pub mod limits;
mod merge_queue;
mod older_waits;
mod place;
mod prompt;
mod resolver;
mod store;
mod submitter;
pub mod telemetry;
mod terminal;
mod terminal_records;
mod window;

pub use agent::*;
pub use change::*;
pub use claim_store::*;
pub use claims::*;
pub use contents::*;
pub use drive::*;
pub use fetcher::*;
pub use halted::*;
pub use held::*;
pub use history::*;
pub use host::*;
pub use inbox::{Follow, FollowedRepository};
pub use kinds::*;
pub use launch::*;
pub use merge_queue::*;
pub use older_waits::{OLDER_WAITING, OLDER_WAITS};
pub use place::*;
pub use prompt::*;
pub use resolver::*;
pub use store::*;
pub use submitter::*;
pub use telemetry::{
    Attributes, HostReading, PlacesStanding, Sends, Signal, StreamAgents, Telemetry,
};
pub use terminal::*;
pub use terminal_records::*;
pub use window::*;

use serde::{Deserialize, Serialize};
use std::fmt;

/// A commit of a repository, by its id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Revision(pub String);

impl Revision {
    pub fn new(id: impl Into<String>) -> Self {
        Revision(id.into())
    }

    /// What stands for the head of a branch that could not be read, or of a
    /// place that has no branch.
    pub fn unread() -> Self {
        Revision(String::new())
    }

    pub fn is_unread(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A place, by the location the place profile made it at, which names
/// one place on the host.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PlaceId(pub String);

impl PlaceId {
    pub fn new(location: impl Into<String>) -> Self {
        PlaceId(location.into())
    }
}

impl fmt::Display for PlaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A moment by the host's clock, in seconds.
pub type Seconds = u64;

/// The drive of a host that is not attached: its own, `local`
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub const LOCAL_DRIVE: &str = "local";

/// The word that flume's store of the host takes in the place of a drive's
/// id, `host`, so its id is `flume_host`. The store belongs to no drive and
/// never syncs, and it holds each message to a role's address
/// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub const HOST_STORE: &str = "host";

/// The drive `local`, which the held state of a place that names no drive
/// reads as (a-places-drive-is-the-one-its-launch-names).
pub fn local_drive() -> String {
    LOCAL_DRIVE.to_string()
}

/// Whether `drive` is `local`, which a place's held state leaves out as JSON.
pub fn is_local_drive(drive: &str) -> bool {
    drive == LOCAL_DRIVE
}

/// The units of a length of time in a settings file, each with its
/// seconds.
const TIME_UNITS: [(char, Seconds); 5] = [
    ('s', 1),
    ('m', 60),
    ('h', 60 * 60),
    ('d', 24 * 60 * 60),
    ('w', 7 * 24 * 60 * 60),
];

/// A length of time as a settings file writes it, a whole number and one
/// unit, `s`, `m`, `h`, `d` or `w`, in seconds. Any other form is refused
/// in words naming the five, a bare number, which counted seconds, in
/// words giving the value to write, and one of more than
/// [`limits::LONGEST_SPAN`] in words naming that
/// (a-length-of-time-is-a-whole-number-and-one-unit).
pub fn read_time(given: &str) -> Result<Seconds, String> {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|digit| digit.is_ascii_digit());
    if digits(given) {
        return Err(format!("{given:?} has no unit: write \"{given}s\""));
    }
    TIME_UNITS
        .iter()
        .find_map(|(unit, scale)| given.strip_suffix(*unit).map(|number| (number, *scale)))
        .filter(|(number, _)| digits(number))
        .and_then(|(number, scale)| number.parse::<Seconds>().ok()?.checked_mul(scale))
        .ok_or_else(|| {
            format!(
                "{given:?} is no length of time: it is a whole number and one unit, s, m, h, d or w"
            )
        })
        .and_then(|time| no_longer_than_held(given, time))
}

/// `time`, read from `given`, where it is no more than
/// [`limits::LONGEST_SPAN`], so no time that is counted from it passes what
/// a store holds.
fn no_longer_than_held(given: &str, time: Seconds) -> Result<Seconds, String> {
    match time <= limits::LONGEST_SPAN {
        true => Ok(time),
        false => Err(format!("{given} is more than 365 days, the longest time")),
    }
}

/// A length of time a place keeps from its start, in seconds: as a
/// settings file writes it, [`read_time`], or as a launch does,
/// [`read_span`].
pub fn read_kept_time(given: &str) -> Result<Seconds, String> {
    read_time(given).or_else(|_| read_span(given))
}

/// A span of time as a command writes it, `<n>`, `<n>s`, `<n>m` or `<n>h`,
/// `<n>` digits, in seconds: a launch's stall bound and its agent's time
/// kept open for an answer are written so. Any other form is refused in
/// words naming the four, and one of more than
/// [`limits::LONGEST_SPAN`] in words naming that.
pub fn read_span(given: &str) -> Result<Seconds, String> {
    let (number, scale) = match given.as_bytes().last() {
        Some(b's') => (&given[..given.len() - 1], 1),
        Some(b'm') => (&given[..given.len() - 1], 60),
        Some(b'h') => (&given[..given.len() - 1], 60 * 60),
        _ => (given, 1),
    };
    Some(number)
        .filter(|number| !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit()))
        .and_then(|number| number.parse::<Seconds>().ok())
        .and_then(|number| number.checked_mul(scale))
        .ok_or_else(|| format!("{given} is no time: it is <n>, <n>s, <n>m or <n>h"))
        .and_then(|span| no_longer_than_held(given, span))
}

#[cfg(test)]
mod round_trip;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_in_each_of_its_four_forms() {
        assert_eq!(read_span("90"), Ok(90));
        assert_eq!(read_span("90s"), Ok(90));
        assert_eq!(read_span("10m"), Ok(600));
        assert_eq!(read_span("1h"), Ok(3600));
        assert_eq!(read_span("0"), Ok(0), "no time at all");
        assert_eq!(read_span("8760h"), Ok(limits::LONGEST_SPAN), "365 days");
        assert!(read_span("8761h").unwrap_err().contains("365 days"));
    }

    #[test]
    fn a_span_in_none_of_them() {
        for given in [
            "soon", "5d", "", "s", "1.5h", "-1m", "+5", " 5", "5 m", "1h30m", "1H",
        ] {
            assert_eq!(
                read_span(given),
                Err(format!("{given} is no time: it is <n>, <n>s, <n>m or <n>h")),
                "{given:?}"
            );
        }
        assert!(read_span(&format!("{}h", u64::MAX)).is_err(), "past a u64");
    }

    #[test]
    fn a_time_has_a_unit() {
        for (given, seconds) in [
            ("0s", 0),
            ("90s", 90),
            ("90m", 5_400),
            ("2h", 7_200),
            ("2d", 172_800),
            ("1w", 604_800),
        ] {
            assert_eq!(read_time(given), Ok(seconds), "{given}");
            assert_eq!(read_kept_time(given), Ok(seconds), "{given}, kept");
        }
        for (given, write) in [("0", "0s"), ("90", "90s")] {
            assert_eq!(
                read_time(given),
                Err(format!("{given:?} has no unit: write {write:?}"))
            );
        }
        assert_eq!(read_kept_time("0"), Ok(0), "a launch's own form");
        assert_eq!(read_kept_time("90"), Ok(90), "a launch's own form");
        assert_eq!(read_time("365d"), Ok(limits::LONGEST_SPAN), "365 days");
        assert!(read_time("53w").unwrap_err().contains("365 days"));
        let past = format!("{}w", u64::MAX);
        for given in [
            "", "s", "soon", "1h30m", "1.5h", "-1m", "+5s", " 5s", "5 m", "1H", "5é", &past,
        ] {
            assert_eq!(
                read_time(given),
                Err(format!(
                    "{given:?} is no length of time: it is a whole number and one unit, s, m, h, d or w"
                ))
            );
            assert!(read_kept_time(given).is_err(), "{given:?}, kept");
        }
    }

    /// A stage and its start with no count count nothing earlier: the
    /// stage's next start begins one, and the start counts from its own
    /// point.
    #[test]
    fn a_start_with_no_count_counts_from_itself() {
        let stage: StageHeld = serde_json::from_value(serde_json::json!({
            "name": "code",
            "state": "ended_short",
            "starts": 2,
            "refused_part": null,
            "end": null,
            "start": {
                "n": 2,
                "started_at": 40,
                "start_head": "c2",
                "made_from": 3,
                "words": "the answer",
                "identity": {
                    "repository": "r1",
                    "place": "fix--one",
                    "stage": "code",
                    "start": 2
                },
                "secret": "s3cret",
                "program": "agent",
                "from": {},
                "settings": {
                    "program": "agent",
                    "model": null,
                    "instructions": null,
                    "beside": null
                },
                "start_record": { "program": "agent", "account": null, "env": {} },
                "record": null,
                "prompt": { "text": "fix it", "carried": false, "sendings": [], "received_at": null },
                "live": false,
                "begun_at": 45,
                "first_quiet": null,
                "last_head": "c3",
                "last_head_move": 50,
                "past_limit": false
            }
        }))
        .expect("a stage reads");
        assert_eq!(stage.counts, None, "the stage counts from its next start");
        let start = stage.start.expect("its start");
        assert_eq!(start.counts, None, "the start began no count earlier");
        assert_eq!(
            start.counted(),
            Counted {
                start: 2,
                at: 40,
                head: Revision::new("c2"),
                made_from: 3,
                boom: None,
            },
            "the start's own point"
        );
        assert_eq!(start.asked, None, "the start took no answer's ask");
        assert_eq!(
            start.last_ask(),
            Ask {
                at: 40,
                head: Revision::new("c2"),
                made_from: 3,
                boom: None,
            },
            "the start's last ask is its own count, with no Boom entry"
        );
        let written = serde_json::to_value(&start).unwrap();
        for field in ["counts", "asked", "boom"] {
            assert!(written.get(field).is_none(), "no {field} written");
        }
    }
}
