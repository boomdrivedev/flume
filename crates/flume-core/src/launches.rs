//! The read of launches and ends past a reader's own position in a
//! drive's store, `flume launches`. A reader with storage of its own
//! follows flume's places from each place's `PlaceLaunched` and
//! `PlaceEnded`, and saves the number of the last event it read with its
//! own act. flume keeps no position for it and no log beside the store
//! (a-reader-keeps-its-own-position). The read goes to the drive's store
//! through the drive store seam, which the command's client asks of flume
//! host (reads-go-through-the-resident).

use crate::{Answer, Engine, LaunchOrEnd, LaunchRead};

impl Engine {
    /// The read past a reader's own position in the store of `drive`,
    /// which may be left out on a host that serves one drive: each launch
    /// and end of every writer that the store's settled order holds past
    /// `after`, in that order, each with its number, its place and its own
    /// event's facts, joined to nothing
    /// (each-event-of-a-place-holds-its-own-facts); and the number of the
    /// last event read, or `after` where it read none. It reads the store
    /// once, with no cached reading, and takes no claim, commits nothing,
    /// settles nothing and writes no document. With no drive named on a
    /// host that serves more than one, it is refused naming `--drive` and
    /// each drive, and where the store cannot be read, naming the drive
    /// and why (a-reader-keeps-its-own-position).
    pub fn launches(&self, drive: Option<&str>, after: u64) -> Answer {
        let drive = match self.reader_drive(drive) {
            Ok(drive) => drive,
            Err(why) => return Answer::refused(why),
        };
        let store = self.drives.store(&drive);
        let read = match store.launches(after) {
            Ok(read) => read,
            Err(why) => {
                return Answer::refused(format!(
                    "the launches and ends of flume's store {} of the drive {drive} could not \
                     be read past {after}: {why}",
                    store.id()
                ))
            }
        };
        let last = read.last().map_or(after, |numbered| numbered.number);
        let launches = read
            .into_iter()
            .filter_map(|numbered| {
                let place = numbered.event.place()?.to_string();
                let facts = match (numbered.event.launch(), numbered.event.end()) {
                    (Some(launch), _) => LaunchOrEnd::Launch(launch),
                    (None, Some(end)) => LaunchOrEnd::End(end),
                    (None, None) => return None,
                };
                Some(LaunchRead {
                    number: numbered.number,
                    place,
                    facts,
                })
            })
            .collect();
        Answer::Launches {
            drive,
            after,
            launches,
            last,
        }
    }
}

#[cfg(test)]
#[path = "tests/launches.rs"]
mod tests;
