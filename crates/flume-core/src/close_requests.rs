//! flume host doing each request to close an elaboration that flume's store
//! holds, `v10.ElaborationCloseRequested`, which the cloud's broker writes from
//! Rollway's own event. flume host reads them as it reads the requests to
//! merge, so one that came while the computer was off is done at its start
//! (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
//!
//! A request names a launch and never an elaboration, so a late one closes no
//! newer place. It is over once the place of its launch holds a close, or its
//! work is over: the place's own `v10.FinishRequested` says so, and a request
//! that is read again does nothing (every-act-of-flume-is-safe-to-repeat). One
//! whose place is still being made waits until it stands. A launch that a
//! request names is neither taken nor launched ([`crate::offers`]).

use crate::elaborations::Closing;
use crate::launch_ids::stands_by;
use crate::merge_requests::of_launch;
use crate::Engine;
use flume_seams::*;
use sha2::{Digest, Sha256};

/// One run of the requests to close of a store: each launch whose place this
/// run closed, the words of what could not be read or done, and each launch
/// whose request waits for a later run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosesDone {
    pub closed: Vec<String>,
    pub refused: Vec<String>,
    pub left: Vec<String>,
}

/// The id by which the place's own events name the request to close `launch`
/// as their cause. The store takes one request of a launch, so its launch
/// names it.
pub fn close_cause(launch: &str) -> String {
    let digest = Sha256::digest(format!("close {launch}").as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    hex[..32].to_string()
}

impl Engine {
    /// Does each request to close that flume's store of the drive `of` holds
    /// and that is not over, in the store's settled order. A request of a place
    /// that another host registered is left to it. Or why the store's requests
    /// cannot be read.
    pub fn answer_closes(&self, of: &str) -> Result<ClosesDone, String> {
        let drive = &*self.drives.store(of);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let mut done = ClosesDone::default();
        let requests = drive.close_requests().map_err(unread)?;
        if requests.is_empty() {
            return Ok(done);
        }
        let places = drive.places().map_err(unread)?;
        for request in requests {
            let launch = &request.launch;
            let stored = places.iter().filter(|facts| of_launch(facts, launch));
            let Some(stored) = stored.max_by_key(|facts| stands_by(facts)) else {
                continue;
            };
            if stored.ended.is_some() || stored.closed.is_some() {
                continue;
            }
            let held = match self.held_here(of, &stored.id) {
                Ok(Some(held)) => held,
                Ok(None) => continue,
                Err(why) => {
                    done.refused.push(waits(launch, &why));
                    done.left.push(launch.clone());
                    continue;
                }
            };
            match held.phase {
                Phase::Live => {}
                Phase::Making { .. } => {
                    done.left.push(launch.clone());
                    continue;
                }
                _ => continue,
            }
            let closing = Closing {
                close: request.close,
                by: request.by.clone(),
                // The page said what the close does, and nothing refuses it.
                forced: true,
                cause: Some(close_cause(launch)),
            };
            match self.close_elaboration(&held.place.id, &closing) {
                Ok(true) => done.closed.push(launch.clone()),
                Ok(false) => {}
                Err(why) => {
                    done.refused.push(waits(launch, &why));
                    done.left.push(launch.clone());
                }
            }
        }
        Ok(done)
    }
}

/// That the request to close `launch` waits for a later run, for `why`.
fn waits(launch: &str, why: &str) -> String {
    format!("the request to close the launch {launch} waits for the next run: {why}")
}
