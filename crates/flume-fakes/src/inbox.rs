use crate::{lock, Log};
use flume_seams::inbox::{Inbox, Kept};
use flume_seams::{Follow, FollowedRepository};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Condvar, Mutex};

/// The host's inbox in memory: each drive's last set of follows kept, a
/// set equal to the drive's kept one, taken as a set, answered `Alike`,
/// and any other answered `Recorded` and kept; a drive with none kept
/// keeps the empty set. A test scripts a drive's refusal, which records
/// nothing, holds a drive's asks until it lets them go, and reads back
/// each ask, its drive and its follows, in order; the log gives each as
/// `keep_follows <drive> <follow ids, comma-separated>`
/// (a-fake-is-proved-by-its-seams-suite-alone).
#[derive(Default)]
pub struct FakeInbox {
    state: Mutex<InboxState>,
    /// Woken at each let-go of a held drive, and at each ask that comes
    /// to wait.
    moved: Condvar,
    pub log: Log,
}

#[derive(Default)]
struct InboxState {
    /// Each drive's last set kept.
    kept: BTreeMap<String, Vec<Follow>>,
    /// Each drive's scripted refusal: its words, and how many asks it
    /// still refuses, none where it stands until answered.
    refused: BTreeMap<String, (String, Option<usize>)>,
    /// The drives whose asks wait until a test lets them go.
    held: BTreeSet<String>,
    /// How many asks of each drive wait now.
    waiting: BTreeMap<String, usize>,
    /// Each ask, its drive and its follows, in order.
    asks: Vec<(String, Vec<Follow>)>,
}

/// A follow as a set compares it: its repositories by name, each with
/// its packages as a set.
fn normal(follow: &Follow) -> (String, String, BTreeMap<String, BTreeSet<String>>) {
    let mut repositories: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for FollowedRepository { name, packages } in &follow.repositories {
        repositories
            .entry(name.clone())
            .or_default()
            .extend(packages.iter().cloned());
    }
    (follow.id.clone(), follow.channel.clone(), repositories)
}

/// `follows` taken as a set.
fn as_set(follows: &[Follow]) -> BTreeSet<(String, String, BTreeMap<String, BTreeSet<String>>)> {
    follows.iter().map(normal).collect()
}

impl FakeInbox {
    pub fn new() -> FakeInbox {
        FakeInbox::default()
    }

    /// Each ask of `drive` refused with `words`, recording nothing, until
    /// [`FakeInbox::answer`].
    pub fn refuse(&self, drive: &str, words: &str) {
        lock(&self.state)
            .refused
            .insert(drive.into(), (words.into(), None));
    }

    /// The next `times` asks of `drive` refused with `words`, recording
    /// nothing, and the asks after them answered.
    pub fn refuse_times(&self, drive: &str, words: &str, times: usize) {
        lock(&self.state)
            .refused
            .insert(drive.into(), (words.into(), Some(times)));
    }

    /// `drive`'s asks answered again.
    pub fn answer(&self, drive: &str) {
        lock(&self.state).refused.remove(drive);
    }

    /// Each ask of `drive` from now waits, unanswered, until
    /// [`FakeInbox::let_go`].
    pub fn hold(&self, drive: &str) {
        lock(&self.state).held.insert(drive.into());
    }

    /// `drive`'s asks that wait, and those after them, go on.
    pub fn let_go(&self, drive: &str) {
        lock(&self.state).held.remove(drive);
        self.moved.notify_all();
    }

    /// How many asks of `drive` wait now.
    pub fn waiting(&self, drive: &str) -> usize {
        lock(&self.state).waiting.get(drive).copied().unwrap_or(0)
    }

    /// Waits on this thread until an ask of `drive` waits, at most
    /// `within`; whether one does.
    pub fn wait_held(&self, drive: &str, within: std::time::Duration) -> bool {
        let state = lock(&self.state);
        let (state, _) = self
            .moved
            .wait_timeout_while(state, within, |state| {
                state.waiting.get(drive).copied().unwrap_or(0) == 0
            })
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.waiting.get(drive).copied().unwrap_or(0) > 0
    }

    /// The set kept for `drive`, as it was last asked; none where none
    /// was kept.
    pub fn kept(&self, drive: &str) -> Option<Vec<Follow>> {
        lock(&self.state).kept.get(drive).cloned()
    }

    /// Each ask, its drive and its follows, in order.
    pub fn asks(&self) -> Vec<(String, Vec<Follow>)> {
        lock(&self.state).asks.clone()
    }

    /// The follows of each ask of `drive`, in order.
    pub fn asks_of(&self, drive: &str) -> Vec<Vec<Follow>> {
        lock(&self.state)
            .asks
            .iter()
            .filter(|(asked, _)| asked == drive)
            .map(|(_, follows)| follows.clone())
            .collect()
    }
}

impl Inbox for FakeInbox {
    fn keep_follows(&self, drive: &str, follows: &[Follow]) -> Result<Kept, String> {
        let ids: Vec<&str> = follows.iter().map(|follow| follow.id.as_str()).collect();
        self.log
            .push(format!("keep_follows {drive} {}", ids.join(",")));
        let mut state = lock(&self.state);
        state.asks.push((drive.into(), follows.to_vec()));
        if state.held.contains(drive) {
            *state.waiting.entry(drive.into()).or_default() += 1;
            self.moved.notify_all();
            state = self
                .moved
                .wait_while(state, |state| state.held.contains(drive))
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(waiting) = state.waiting.get_mut(drive) {
                *waiting -= 1;
            }
        }
        if let Some((words, left)) = state.refused.get_mut(drive) {
            let words = words.clone();
            match left {
                None => return Err(words),
                Some(0) => {
                    state.refused.remove(drive);
                }
                Some(times) => {
                    *times -= 1;
                    if *times == 0 {
                        state.refused.remove(drive);
                    }
                    return Err(words);
                }
            }
        }
        let alike = as_set(state.kept.get(drive).map_or(&[][..], Vec::as_slice)) == as_set(follows);
        if alike {
            return Ok(Kept::Alike);
        }
        state.kept.insert(drive.into(), follows.to_vec());
        Ok(Kept::Recorded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    fn follow(id: &str, repository: &str) -> Follow {
        Follow {
            id: id.into(),
            channel: "stable".into(),
            repositories: vec![FollowedRepository {
                name: repository.into(),
                packages: vec![format!("pkg:github/{repository}")],
            }],
        }
    }

    /// seam-fakes' "Recorded, alike and refused" and "A held ask".
    #[test]
    fn the_fake_inbox_keeps_each_drives_follows() {
        let inbox = FakeInbox::new();
        let first = follow("4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60", "madswan/web");
        let second = follow("5a2d3b0f-9c4e-4d6f-8b80-2c3d4e5f6071", "madswan/api");
        assert_eq!(
            inbox.keep_follows("atlas", std::slice::from_ref(&first)),
            Ok(Kept::Recorded)
        );
        assert_eq!(
            inbox.keep_follows("atlas", std::slice::from_ref(&first)),
            Ok(Kept::Alike)
        );
        inbox.refuse("atlas", "held");
        assert_eq!(
            inbox.keep_follows("atlas", &[first.clone(), second.clone()]),
            Err("held".to_string())
        );
        assert_eq!(inbox.kept("atlas"), Some(vec![first.clone()]));
        let asks = inbox.asks();
        assert_eq!(asks.len(), 3, "{asks:?}");
        assert!(asks.iter().all(|(drive, _)| drive == "atlas"), "{asks:?}");
        assert_eq!(asks[2].1, vec![first.clone(), second.clone()]);
        assert_eq!(inbox.log.count("keep_follows"), 3);

        // A held ask answers only once the test lets it go.
        let inbox = Arc::new(FakeInbox::new());
        inbox.hold("boreas");
        let asking = {
            let inbox = inbox.clone();
            let first = first.clone();
            std::thread::spawn(move || inbox.keep_follows("boreas", &[first]))
        };
        assert!(
            inbox.wait_held("boreas", Duration::from_secs(10)),
            "the ask came"
        );
        std::thread::sleep(Duration::from_millis(50));
        assert!(!asking.is_finished(), "the held ask answered");
        assert_eq!(inbox.waiting("boreas"), 1);
        inbox.let_go("boreas");
        assert_eq!(asking.join().expect("the ask"), Ok(Kept::Recorded));
        assert_eq!(inbox.waiting("boreas"), 0);
    }
}
