//! The profiles' tests: each seam's scenarios against its profile on
//! scratch repositories, one module per profile (106, design 18). They
//! sit under `profiles/`, as the profiles do, since each names its tool
//! (core.1).

#[path = "../common/mod.rs"]
mod common;

mod agent_claude;
mod built_in;
mod change_openspec;
mod drive_livestore;
mod hooks;
mod hooks_claude;
mod kinds_weir;
mod merge_queue_sluice_documents;
mod place_git_worktree;
mod store_state_dir;
mod terminal_herdr_shell;
mod terminal_printed;
mod window_ghostty;
mod window_printed;
mod window_terminal;
