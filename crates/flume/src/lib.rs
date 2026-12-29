//! flume's binary's library: the profiles of each seam built in, git as
//! they read a repository, the shell lines the terminal profiles write,
//! an agents table's mode and its programs' own settings as a declaration,
//! the host's configuration and a launch write them, the host's facts and
//! git's history as the core reads them, and the telemetry it sends
//! (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says). The
//! binary's commands build the core over them. The tests under `tests/`
//! run the seams' scenarios against them
//! (one-conformance-suite-holds-every-profile-to-flumes-contracts).

pub mod commands;
pub mod context;
pub mod git;
pub mod host;
pub mod kept_status;
pub mod line;
pub mod messages;
pub mod mode;
pub mod names;
pub mod own;
pub mod per_program;
pub mod profiles;
pub mod resident;
pub mod served;
pub mod shell;
pub mod telemetry;
pub mod version;

/// The fence of each unit test's git, the one the tests under `tests/`
/// hold (a-host-fetches-only-for-an-act-even-under-load).
#[cfg(test)]
#[path = "../tests/common/git_fence.rs"]
pub(crate) mod git_fence;
