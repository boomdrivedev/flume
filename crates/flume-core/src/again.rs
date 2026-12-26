//! What a store refused and flume tries again by itself, each time after a
//! longer wait, up to ten minutes. It is this process's memory alone: after
//! a restart each is tried at once.

use flume_seams::Seconds;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How long the first wait is; each after it is twice as long.
const FIRST: Seconds = 10;

/// The longest wait.
const LONGEST: Seconds = 10 * 60;

/// What was refused, by what it is of.
#[derive(Debug, Default)]
pub(crate) struct Again {
    held: Mutex<BTreeMap<String, Refused>>,
}

/// One refusal that stands.
#[derive(Clone, Copy, Debug)]
struct Refused {
    /// How long flume waits after the last refusal.
    wait: Seconds,
    /// When it tries again.
    next: Seconds,
}

impl Again {
    fn held(&self) -> MutexGuard<'_, BTreeMap<String, Refused>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether `of` is tried at `now`: nothing of it was refused, or its
    /// wait is over.
    pub fn due(&self, of: &str, now: Seconds) -> bool {
        self.held()
            .get(of)
            .is_none_or(|refused| now >= refused.next)
    }

    /// `of` was refused at `now`.
    pub fn refused(&self, of: &str, now: Seconds) {
        let mut held = self.held();
        let wait = held
            .get(of)
            .map_or(FIRST, |refused| (refused.wait * 2).min(LONGEST));
        let next = now.saturating_add(wait);
        held.insert(of.to_string(), Refused { wait, next });
    }

    /// `of` was taken, or nothing asks for it any more.
    pub fn over(&self, of: &str) {
        self.held().remove(of);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_wait_is_longer_up_to_ten_minutes() {
        let again = Again::default();
        let mut now = 100;
        assert!(again.due("a", now));
        let mut waits = vec![];
        for _ in 0..9 {
            again.refused("a", now);
            let wait = (1..).find(|wait| again.due("a", now + wait)).expect("due");
            waits.push(wait);
            now += wait;
        }
        assert_eq!(waits, [10, 20, 40, 80, 160, 320, 600, 600, 600]);
        assert!(again.due("b", now));
        again.over("a");
        assert!(again.due("a", now));
    }
}
