//! The engine's scenarios over the fakes, each named for the statement's
//! scenario it plays where it has one, and each citing its clauses as
//! data.

pub mod account_pools;
pub mod agent_effort;
pub mod agent_model;
pub mod agent_modes;
pub mod agent_programs;
pub mod agent_settings;
pub mod answers;
pub mod base_places;
pub mod batches;
pub mod caller_acts;
pub mod caller_waits;
pub mod carried_conversations;
pub mod command_stages;
pub mod drive_store;
pub mod end_delivery;
pub mod held_state;
pub mod hibernation;
pub mod host_layers;
pub mod host_queue;
pub mod kind_sources;
pub mod labels;
pub mod launching;
pub mod list;
pub mod made_things;
pub mod messages;
pub mod open;
pub mod open_sessions;
pub mod own_settings;
pub mod place_line;
pub mod place_status;
pub mod places;
pub mod question_moves;
pub mod relay;
pub mod repeating_stages;
pub mod restart;
pub mod role_waking;
pub mod running_through;
pub mod sessions;
pub mod settling;
pub mod stage_runs;
pub mod standing_roles;
pub mod start_integrity;
pub mod starts;
pub mod statecharts;
pub mod stream_terminals;
pub mod streams;
pub mod telemetry;
pub mod tidying;
pub mod world;

use crate::Scenario;

/// Every engine scenario.
pub fn scenarios() -> Vec<Scenario<()>> {
    let mut every = vec![];
    every.extend(held_state::scenarios());
    every.extend(launching::scenarios());
    every.extend(settling::scenarios());
    every.extend(running_through::scenarios());
    every.extend(stage_runs::scenarios());
    every.extend(starts::scenarios());
    every.extend(caller_acts::scenarios());
    every.extend(place_status::scenarios());
    every.extend(place_line::scenarios());
    every.extend(tidying::scenarios());
    every.extend(restart::scenarios());
    every.extend(answers::scenarios());
    every.extend(places::scenarios());
    every.extend(host_queue::scenarios());
    every.extend(agent_settings::scenarios());
    every.extend(agent_modes::scenarios());
    every.extend(agent_effort::scenarios());
    every.extend(agent_model::scenarios());
    every.extend(agent_programs::scenarios());
    every.extend(end_delivery::scenarios());
    every.extend(caller_waits::scenarios());
    every.extend(made_things::scenarios());
    every.extend(role_waking::scenarios());
    every.extend(messages::scenarios());
    every.extend(batches::scenarios());
    every.extend(repeating_stages::scenarios());
    every.extend(streams::scenarios());
    every.extend(sessions::scenarios());
    every.extend(labels::scenarios());
    every.extend(host_layers::scenarios());
    every.extend(account_pools::scenarios());
    every.extend(start_integrity::scenarios());
    every.extend(carried_conversations::scenarios());
    every.extend(kind_sources::scenarios());
    every.extend(stream_terminals::scenarios());
    every.extend(open::scenarios());
    every.extend(list::scenarios());
    every.extend(own_settings::scenarios());
    every.extend(hibernation::scenarios());
    every.extend(base_places::scenarios());
    every.extend(open_sessions::scenarios());
    every.extend(standing_roles::scenarios());
    every.extend(relay::scenarios());
    every.extend(telemetry::scenarios());
    every.extend(statecharts::scenarios());
    every.extend(command_stages::scenarios());
    every.extend(question_moves::scenarios());
    every
}
