//! One scriptable fake for each of flume's eleven seams, and for the claim
//! store, the claims of the hand-overs in flight, the submitter flume host
//! is for each place, git's history, the host and the telemetry
//! the core hands its signals to: a test sets what
//! each answers, its refusals and unknowns among them, and reads back every
//! call made of it, in order. The fake clock moves only when a test advances
//! it or a command sleeps on it. Each fake passes its seam's scenarios in the
//! conformance suite, the same ones a profile runs
//! (a-fake-is-proved-by-its-seams-suite-alone).

mod agent;
mod change;
mod claim_store;
mod claims;
mod drive;
mod fetcher;
mod gate;
mod git;
mod host;
mod inbox;
mod kinds;
mod log;
mod merge_queue;
mod place;
mod resolver;
mod starts;
mod store;
mod submitter;
mod telemetry;
mod terminal;
mod terminal_records;
mod window;

pub use agent::FakeAgent;
pub use change::FakeChange;
pub use claim_store::{FakeClaimStore, CLAIMS_REPOSITORY, KEPT_KINDS};
pub use claims::FakeClaims;
pub use drive::{every_version_but, FakeDriveStore, FakeDriveStores, StopAt, STOPS};
pub use fetcher::FakeFetcher;
pub use flume_events::made_up_work_id;
pub use flume_events::v10::CallType;
pub use gate::Gate;
pub use git::{commit, FakeGit, FakeHistory};
pub use host::{
    source_file, unsaid_changes, with_a_clock_that_moves, FakeHost, FAKE_MACHINE, HOST_LOCK,
    LAUNCHER, SOURCES,
};
pub use inbox::FakeInbox;
pub use kinds::{kind_identity, package_dir, packaged, FakeKinds};
pub use log::Log;
pub use merge_queue::{
    a_submission, FakeMergeQueue, Plan, RequestIs, ANSWER_LOST, HELD_WITHOUT_WORDS, QUEUE_REMOTE,
};
pub use place::{place_location, FakePlace};
pub use resolver::FakeResolver;
pub use starts::not_begun;
pub use store::FakeStore;
pub use submitter::FakeSubmitter;
pub use telemetry::FakeTelemetry;
pub use terminal::{FakeTerminal, FAKE_LOST};
pub use terminal_records::FakeTerminalRecords;
pub use window::FakeWindow;

use std::sync::{Mutex, MutexGuard};

/// The guard of a fake's state, read through a panic a scenario caught.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
