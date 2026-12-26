//! A terminal's records in memory.

use crate::{lock, Log};
use flume_seams::{RecordsOf, TerminalRecords};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// The records of one terminal in memory, in the order in which each was
/// last written, each read of a record's text logged as `read <key>` and
/// each write as `put <key>` or `remove <key>`.
#[derive(Default)]
pub struct FakeTerminalRecords {
    records: Mutex<Vec<(String, String)>>,
    unreadable: Mutex<Option<String>>,
    unwritable: Mutex<Option<String>>,
    pub log: Log,
}

impl FakeTerminalRecords {
    /// Every read refused with `reason`, until it is none.
    pub fn unreadable(&self, reason: Option<&str>) {
        *lock(&self.unreadable) = reason.map(str::to_string);
    }

    /// Every write that would change a record refused with `reason`, until
    /// it is none.
    pub fn unwritable(&self, reason: Option<&str>) {
        *lock(&self.unwritable) = reason.map(str::to_string);
    }

    /// Every record as it stands, past the log.
    pub fn all(&self) -> Vec<(String, String)> {
        lock(&self.records).clone()
    }

    /// Records in memory for each terminal's profile, each profile's the
    /// same at each ask.
    pub fn of_each() -> RecordsOf {
        let each: Mutex<BTreeMap<String, Arc<FakeTerminalRecords>>> = Mutex::default();
        Arc::new(move |terminal: &str| {
            let mut each = lock(&each);
            let of: Arc<dyn TerminalRecords> =
                each.entry(terminal.to_string()).or_default().clone();
            of
        })
    }

    fn readable(&self) -> Result<(), String> {
        lock(&self.unreadable).clone().map_or(Ok(()), Err)
    }

    fn writable(&self) -> Result<(), String> {
        lock(&self.unwritable).clone().map_or(Ok(()), Err)
    }
}

impl TerminalRecords for FakeTerminalRecords {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        self.readable()?;
        self.log.push(format!("read {key}"));
        let records = lock(&self.records);
        let found = records.iter().find(|(held, _)| held == key);
        Ok(found.map(|(_, text)| text.clone()))
    }

    fn every(&self, prefix: &str) -> Result<Vec<(String, String)>, String> {
        self.readable()?;
        let records = lock(&self.records);
        let found: Vec<(String, String)> = records
            .iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .cloned()
            .collect();
        for (key, _) in &found {
            self.log.push(format!("read {key}"));
        }
        Ok(found)
    }

    fn put(&self, key: &str, text: &str) -> Result<(), String> {
        self.readable()?;
        let mut records = lock(&self.records);
        if records
            .iter()
            .any(|(held, kept)| held == key && kept == text)
        {
            return Ok(());
        }
        self.writable()?;
        if key.is_empty() || key.chars().count() > 200 {
            return Err(format!(
                "the key `{key}` is empty or longer than 200 characters"
            ));
        }
        self.log.push(format!("put {key}"));
        records.retain(|(held, _)| held != key);
        records.push((key.to_string(), text.to_string()));
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        self.readable()?;
        let mut records = lock(&self.records);
        if !records.iter().any(|(held, _)| held == key) {
            return Ok(());
        }
        self.writable()?;
        self.log.push(format!("remove {key}"));
        records.retain(|(held, _)| held != key);
        Ok(())
    }
}
