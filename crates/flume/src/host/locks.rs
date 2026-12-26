//! The locks over the host's room and over each place's settle. flume host
//! is the one process of the host that starts agents and settles places
//! (each-command-of-flume-asks-flume-host), so each lock stands in its
//! memory alone, and no file of it is written. It is named by flume's state
//! folder, which one flume host serves, so each reading of the host that
//! flume host builds takes the same one.

use flume_seams::RoomGuard;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// The locks held now, each by the state folder and what it is over.
static HELD: Mutex<BTreeSet<(PathBuf, String)>> = Mutex::new(BTreeSet::new());
static FREED: Condvar = Condvar::new();

fn held() -> MutexGuard<'static, BTreeSet<(PathBuf, String)>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One lock, held until it is dropped.
struct Lock((PathBuf, String));

impl Drop for Lock {
    fn drop(&mut self) {
        held().remove(&self.0);
        FREED.notify_all();
    }
}

/// The lock over `over` of the host whose state folder is `state`. Where
/// another holds it, this waits for it where `waits`, and otherwise takes
/// none.
pub(super) fn take(state: &Path, over: &str, waits: bool) -> Option<RoomGuard> {
    let key = (state.to_path_buf(), over.to_string());
    let mut locks = held();
    while !locks.insert(key.clone()) {
        if !waits {
            return None;
        }
        locks = FREED.wait(locks).unwrap_or_else(PoisonError::into_inner);
    }
    Some(RoomGuard::new(Lock(key)))
}
