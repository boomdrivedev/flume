//! What flume made in the terminals of this computer: the records of each
//! terminal's profile, kept in the computer's own store as its events
//! `TerminalRecordChanged` and `TerminalRecordRemoved`
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). A record's text
//! is a material of the computer's own folder that its event names by its
//! fingerprint, written before the event and read by the host's user alone.
//! The records are read from the events once and held in memory, and each
//! use takes the events that came since.

use super::materials::{self, fingerprint};
use crate::joined::Clock;
use flume_seams::host_store::{v1, Event};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The records of every terminal of this computer. One lock holds them from
/// a write's read to its commit, so every engine of a process shares one.
#[derive(Clone)]
pub struct Terminals {
    drives: Arc<dyn DriveStores>,
    store: Arc<dyn Store>,
    clock: Clock,
    every: Arc<Mutex<Every>>,
}

#[derive(Default)]
struct Every {
    /// The number of the last event taken from the store.
    read: u64,
    /// Each record that stands, by its terminal's profile and its key.
    records: BTreeMap<(String, String), Held>,
}

/// One record as its last event leaves it.
struct Held {
    /// The number of that event.
    written: u64,
    /// The fingerprint of its text.
    file: String,
    /// Its text, once read or written here.
    text: Option<String>,
}

impl Every {
    /// Takes each event that the store holds past the last one taken.
    fn catch_up(&mut self, records: &dyn HostRecords) -> Result<(), String> {
        for (number, event) in records.own_records(self.read)? {
            self.read = number;
            match event {
                Event::TerminalRecordChanged(of) => {
                    let held = Held {
                        written: number,
                        file: of.record_file.0,
                        text: None,
                    };
                    self.records.insert((of.terminal.0, of.key.0), held);
                }
                Event::TerminalRecordRemoved(of) => {
                    self.records.remove(&(of.terminal.0, of.key.0));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Held {
    /// The record's text, or why the file that holds it cannot be read.
    fn text(&mut self, store: &dyn Store, terminal: &str, key: &str) -> Result<String, String> {
        if let Some(text) = &self.text {
            return Ok(text.clone());
        }
        let text = materials::read(store, &folder(), &self.file)?.ok_or_else(|| {
            format!(
                "the file {} of the record {key} of the terminal {terminal} is missing",
                self.file
            )
        })?;
        self.text = Some(text.clone());
        Ok(text)
    }
}

impl Terminals {
    /// The records in the computer's own store of `drives`, their texts in
    /// its folder of `store`, the time and the cause of each write from
    /// `clock`.
    pub fn new(drives: Arc<dyn DriveStores>, store: Arc<dyn Store>, clock: Clock) -> Terminals {
        Terminals {
            drives,
            store,
            clock,
            every: Arc::default(),
        }
    }

    /// The records of the terminal whose profile is `terminal`.
    pub fn of(&self, terminal: &str) -> Arc<dyn TerminalRecords> {
        Arc::new(OfTerminal {
            terminal: terminal.to_string(),
            of: self.clone(),
        })
    }

    /// The records of each terminal, by its profile's name.
    pub fn of_each(&self) -> RecordsOf {
        let every = self.clone();
        Arc::new(move |terminal: &str| every.of(terminal))
    }

    /// The records as the store holds them now, held until dropped, with
    /// the store. Or why it cannot be read.
    fn caught_up(&self) -> Result<(MutexGuard<'_, Every>, Arc<dyn HostRecords>), String> {
        let records = self.drives.host_records();
        let mut every = self.every.lock().unwrap_or_else(PoisonError::into_inner);
        every.catch_up(&*records)?;
        Ok((every, records))
    }
}

/// The records of one terminal's profile.
struct OfTerminal {
    terminal: String,
    of: Terminals,
}

impl OfTerminal {
    fn key(&self, key: &str) -> (String, String) {
        (self.terminal.clone(), key.to_string())
    }
}

impl TerminalRecords for OfTerminal {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let (mut every, _) = self.of.caught_up()?;
        let held = every.records.get_mut(&self.key(key));
        held.map(|held| held.text(&*self.of.store, &self.terminal, key))
            .transpose()
    }

    fn every(&self, prefix: &str) -> Result<Vec<(String, String)>, String> {
        let (mut every, _) = self.of.caught_up()?;
        let mut found = vec![];
        for ((terminal, key), held) in &mut every.records {
            if *terminal == self.terminal && key.starts_with(prefix) {
                let text = held.text(&*self.of.store, terminal, key)?;
                found.push((held.written, key.clone(), text));
            }
        }
        found.sort_by_key(|(written, _, _)| *written);
        Ok(found
            .into_iter()
            .map(|(_, key, text)| (key, text))
            .collect())
    }

    fn put(&self, key: &str, text: &str) -> Result<(), String> {
        let (mut every, records) = self.of.caught_up()?;
        let file = fingerprint(text);
        if let Some(held) = every.records.get_mut(&self.key(key)) {
            if held.file == file {
                // A text not read yet may have lost its file.
                if held.text.is_none() {
                    materials::write(&*self.of.store, &folder(), text)?;
                    held.text = Some(text.to_string());
                }
                return Ok(());
            }
        }
        let (now, cause, _) = (self.of.clock)();
        let event: Event = v1::TerminalRecordChanged {
            at: rfc3339_of(now).into(),
            cause: cause.into(),
            key: key.to_string().into(),
            record_file: file.clone().into(),
            terminal: self.terminal.clone().into(),
        }
        .into();
        event.check().map_err(|refused| refused.to_string())?;
        materials::write(&*self.of.store, &folder(), text)?;
        records.record(&[event])?;
        // The store holds the record now, so a read that fails here is
        // made again by the next use.
        if every.catch_up(&*records).is_ok() {
            let held = every.records.get_mut(&self.key(key));
            if let Some(held) = held.filter(|held| held.file == file) {
                held.text = Some(text.to_string());
            }
        }
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        let (every, records) = self.of.caught_up()?;
        if !every.records.contains_key(&self.key(key)) {
            return Ok(());
        }
        let (now, cause, _) = (self.of.clock)();
        let event = v1::TerminalRecordRemoved {
            at: rfc3339_of(now).into(),
            cause: cause.into(),
            key: key.to_string().into(),
            terminal: self.terminal.clone().into(),
        };
        records.record(&[event.into()])
    }
}

/// The folder of the files that hold the records.
fn folder() -> PlaceId {
    PlaceId::new(HOST_STORE)
}

#[cfg(test)]
#[path = "../tests/terminals.rs"]
mod tests;
