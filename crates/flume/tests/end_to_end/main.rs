//! flume's integration tests, one program, so that a change links them
//! once: each file is a module of it, and so is each of the profiles' tests,
//! under `profiles/`.
//!
//! The tests share a process and run side by side, so a test gives what it
//! sets of a process to the child that it starts. A test that must own its
//! whole process is a program of its own, which says why at its head.

#[path = "../common/mod.rs"]
mod common;
#[path = "../profiles/mod.rs"]
mod profiles;

mod act_limits;
mod answers;
mod asked;
mod attach;
mod cloud;
mod code_workspaces;
mod command_line;
mod commands;
mod drive_workspaces;
mod dropped;
mod event_forms;
mod goings;
mod host;
mod offered_places;
mod real_stores;
mod scratch;
mod settle_costs;
mod socket;
mod stuck_agents;
mod telemetry;
mod views;
