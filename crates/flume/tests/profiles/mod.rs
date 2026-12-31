//! The profiles' tests: each seam's scenarios against its profile on
//! scratch repositories, one module per profile
//! (one-conformance-suite-holds-every-profile-to-flumes-contracts). They
//! sit under `profiles/`, as the profiles do, since each names its tool
//! (code-outside-a-profile-names-no-tool).

mod agent_claude;
mod agent_claude_session;

mod agent_common;
mod built_in;
mod change_openspec;
mod claims_boom;
mod drive_livestore;
mod held_status;
mod hooks;
mod hooks_claude;
mod inbox_millpond;
mod kept_status;
mod kinds_weir;
mod merge_queue_sluice_documents;
pub mod pane_stand_in;
pub(crate) mod place_git_worktree;
mod session_host;
mod store_state_dir;
mod terminal_herdr_shell;
mod terminal_hooks;
mod terminal_printed;
mod window_ghostty;
mod window_printed;
mod window_terminal;
