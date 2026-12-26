//! What flume made in this computer's terminals, as a process other than
//! flume host reads it. flume host alone writes the computer's own store
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive), so such a
//! process reads the events over flume host's socket and the texts from the
//! computer's own folder. A person's relay is one: it finds a pane that
//! moved, and keeps where it is in its own memory alone, while flume host
//! finds it at its own next look. It is no profile and names no tool
//! (code-outside-a-profile-names-no-tool).

use flume_core::machine::terminals::Terminals;
use flume_seams::{RecordsOf, TerminalRecords};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The records of each terminal, as a process beside the flume host on the
/// state folder `state` reads them. Each read is refused, in words, while no
/// flume host answers.
pub fn beside_flume_host(state: &Path) -> RecordsOf {
    let drives = crate::served::SocketDrives::new(crate::served::socket_of(state));
    let store = crate::profiles::store::state_dir::StateDir::at(state);
    let clock = || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        (
            now.map_or(0, |now| now.as_secs()),
            "terminal".to_string(),
            None,
        )
    };
    let kept = Terminals::new(Arc::new(drives), Arc::new(store), Arc::new(clock));
    Arc::new(move |terminal: &str| {
        let beside: Arc<dyn TerminalRecords> = Arc::new(Beside {
            kept: kept.of(terminal),
            own: Mutex::default(),
        });
        beside
    })
}

/// What this process found of one record since flume host wrote it.
struct Found {
    /// The record's text as flume host wrote it.
    over: String,
    /// Its text as this process found it, none where what it names is gone.
    text: Option<String>,
}

/// The records of one terminal: flume host's, and over each what this
/// process found since, until flume host writes that record again. It makes
/// no record of its own.
struct Beside {
    kept: Arc<dyn TerminalRecords>,
    own: Mutex<BTreeMap<String, Found>>,
}

impl Beside {
    fn own(&self) -> MutexGuard<'_, BTreeMap<String, Found>> {
        self.own.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The record under `key`, `text` as flume host keeps it.
    fn seen(&self, key: &str, text: String) -> Option<String> {
        match self.own().get(key) {
            Some(found) if found.over == text => found.text.clone(),
            _ => Some(text),
        }
    }
}

impl TerminalRecords for Beside {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let kept = self.kept.get(key)?;
        Ok(kept.and_then(|text| self.seen(key, text)))
    }

    fn every(&self, prefix: &str) -> Result<Vec<(String, String)>, String> {
        let kept = self.kept.every(prefix)?.into_iter();
        Ok(kept
            .filter_map(|(key, text)| self.seen(&key, text).map(|text| (key, text)))
            .collect())
    }

    /// Refused for a record that flume host does not keep, as nothing would
    /// find what it names once this process ends.
    fn put(&self, key: &str, text: &str) -> Result<(), String> {
        let Some(over) = self.kept.get(key)? else {
            return Err(format!(
                "flume host alone keeps what is made in a terminal, so the record {key} is not kept"
            ));
        };
        let text = Some(text.to_string());
        self.own().insert(key.to_string(), Found { over, text });
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        if let Some(over) = self.kept.get(key)? {
            self.own()
                .insert(key.to_string(), Found { over, text: None });
        }
        Ok(())
    }

    fn makes(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::FakeTerminalRecords;

    fn beside() -> (Arc<FakeTerminalRecords>, Beside) {
        let host = Arc::new(FakeTerminalRecords::default());
        let own = Beside {
            kept: host.clone(),
            own: Mutex::default(),
        };
        (host, own)
    }

    fn text(of: &str) -> Option<String> {
        Some(of.to_string())
    }

    #[test]
    fn what_this_process_finds_stands_until_flume_host_writes_the_record_again() {
        let (host, beside) = beside();
        host.put("agent/one", "at 1").expect("flume host's record");
        beside.put("agent/one", "at 2").expect("found here");
        assert_eq!(beside.get("agent/one"), Ok(text("at 2")));
        assert_eq!(
            beside.every("agent/"),
            Ok(vec![("agent/one".to_string(), "at 2".to_string())])
        );
        assert_eq!(host.get("agent/one"), Ok(text("at 1")), "flume host's");
        host.put("agent/one", "at 3").expect("flume host's look");
        assert_eq!(beside.get("agent/one"), Ok(text("at 3")));
        beside.remove("agent/one").expect("gone here");
        assert_eq!(beside.get("agent/one"), Ok(None));
        assert_eq!(beside.every("agent/"), Ok(vec![]));
        assert_eq!(host.get("agent/one"), Ok(text("at 3")), "flume host's");
    }

    #[test]
    fn a_record_flume_host_does_not_keep_is_refused() {
        let (host, beside) = beside();
        let refused = beside.put("agent/one", "at 1").expect_err("no record made");
        assert!(refused.contains("agent/one"), "{refused}");
        assert_eq!(host.all(), vec![]);
        beside.remove("agent/one").expect("none stands");
    }

    #[test]
    fn with_no_flume_host_each_read_says_so() {
        let state = tempfile::tempdir().expect("a state folder");
        let records = beside_flume_host(state.path())("first");
        for said in [
            records.get("agent/one").map(|_| ()),
            records.every("").map(|_| ()),
            records.put("agent/one", "{}"),
            records.remove("agent/one"),
        ] {
            assert!(said.is_err(), "read as no record");
        }
    }
}
