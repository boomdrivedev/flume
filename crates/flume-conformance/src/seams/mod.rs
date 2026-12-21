//! The seam scenarios, which hold each seam to its contract, one file per
//! seam. Each scenario is a function generic over its seam's harness,
//! which hands it the seam and arranges what it needs, so a profile unit
//! runs the same scenarios against its real tool as the fakes pass
//! (one-conformance-suite-holds-every-profile-to-flumes-contracts,
//! a-fake-is-proved-by-its-seams-suite-alone). Each file's list sits
//! below its seam's marker, and a profile unit appends scenarios of its
//! own at the list's end.

pub mod agent;
pub mod change;
pub mod claim_store;
pub mod claims;
pub mod drive;
pub mod fetcher;
pub mod history;
pub mod inbox;
pub mod kinds;
pub mod merge_queue;
pub mod place;
pub mod store;
pub mod terminal;
pub mod window;
