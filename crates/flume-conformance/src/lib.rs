//! flume's conformance suite: the seam scenarios, each generic over its
//! seam's trait so a profile unit runs them against its real tool as the
//! fakes pass them here, and the engine's scenarios over the fakes
//! (one-conformance-suite-holds-every-profile-to-flumes-contracts). Every
//! scenario carries, as data, the numbers of the statement's clauses it
//! cites, which the coverage check reads.

pub mod clauses;
pub mod coverage;
pub mod engine;
pub mod fake_harness;
pub mod kept;
pub mod no_tool;
pub mod scenario;
pub mod seams;
pub mod suite;

pub use scenario::{Outcome, Scenario};
