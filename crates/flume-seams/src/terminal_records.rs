//! What flume made in a terminal, as records that a terminal's profile
//! keeps: each a JSON text of the profile's own under a key, in the
//! computer's own store and no file of the profile's
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). A profile reads
//! and writes its own records alone.

use std::sync::Arc;

/// The records of one terminal's profile. A store that cannot be read is
/// said in words and never read as no record
/// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
pub trait TerminalRecords: Send + Sync {
    /// The text of the record under `key`, none where none stands. Or why
    /// it cannot be read.
    fn get(&self, key: &str) -> Result<Option<String>, String>;

    /// Each record whose key starts with `prefix`, with its key, in the
    /// order in which the records were last written. Or why they cannot be
    /// read.
    fn every(&self, prefix: &str) -> Result<Vec<(String, String)>, String>;

    /// Keeps `text` under `key`, a key of at most 200 characters. The text
    /// that stands there already is written no second time and keeps its
    /// place in the order. Or why it is not kept.
    fn put(&self, key: &str, text: &str) -> Result<(), String>;

    /// Drops the record under `key`, where one stands. Or why it stands on.
    fn remove(&self, key: &str) -> Result<(), String>;

    /// Whether this process is the one that makes the computer's records.
    /// A process beside flume host makes none.
    fn makes(&self) -> bool {
        true
    }
}

/// The records of the terminal whose profile has the name given.
pub type RecordsOf = Arc<dyn Fn(&str) -> Arc<dyn TerminalRecords> + Send + Sync>;
