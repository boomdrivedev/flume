//! The engine's scenarios over the fakes, one test for each area, so a
//! task names the scenarios it changes (design 13).

use flume_conformance::engine::*;
use flume_conformance::scenario::pass_all;
use flume_conformance::Scenario;

/// Every scenario of the modules `of`.
fn of(modules: &[fn() -> Vec<Scenario<()>>]) -> Vec<Scenario<()>> {
    modules.iter().flat_map(|scenarios| scenarios()).collect()
}

#[test]
fn the_place_machine_scenarios_pass() {
    pass_all("place machine", &of(&[place_machine::scenarios]), || ());
}

#[test]
fn the_launching_scenarios_pass() {
    pass_all(
        "launching",
        &of(&[
            launching::scenarios,
            starts::scenarios,
            start_integrity::scenarios,
            kind_sources::scenarios,
            host_queue::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_agent_scenarios_pass() {
    pass_all(
        "agents",
        &of(&[
            agent_settings::scenarios,
            agent_modes::scenarios,
            agent_effort::scenarios,
            own_settings::scenarios,
            account_pools::scenarios,
            carried_conversations::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_settling_scenarios_pass() {
    pass_all(
        "settling",
        &of(&[
            settling::scenarios,
            running_through::scenarios,
            stage_runs::scenarios,
            repeating_stages::scenarios,
            made_things::scenarios,
            batches::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_caller_scenarios_pass() {
    pass_all(
        "callers",
        &of(&[
            caller_acts::scenarios,
            caller_waits::scenarios,
            answers::scenarios,
            messages::scenarios,
            held_state::scenarios,
            restart::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_ending_scenarios_pass() {
    pass_all(
        "ending",
        &of(&[
            end_delivery::scenarios,
            role_waking::scenarios,
            standing_roles::scenarios,
            relay::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_base_place_scenarios_pass() {
    pass_all("base places", &of(&[base_places::scenarios]), || ());
}

#[test]
fn the_hibernation_scenarios_pass() {
    pass_all(
        "hibernation",
        &of(&[
            hibernation::scenarios,
            open_sessions::scenarios,
            sessions::scenarios,
            streams::scenarios,
            labels::scenarios,
            stream_terminals::scenarios,
            open::scenarios,
        ]),
        || (),
    );
}

#[test]
fn the_tidying_scenarios_pass() {
    pass_all(
        "tidying",
        &of(&[tidying::scenarios, places::scenarios]),
        || (),
    );
}

#[test]
fn the_statechart_scenarios_pass() {
    pass_all("statecharts", &of(&[statecharts::scenarios]), || ());
}

#[test]
fn the_status_scenarios_pass() {
    pass_all(
        "status",
        &of(&[
            place_status::scenarios,
            place_line::scenarios,
            list::scenarios,
            host_layers::scenarios,
            telemetry::scenarios,
        ]),
        || (),
    );
}

#[test]
fn every_module_of_the_engines_scenarios_runs_in_an_area() {
    let areas = of(&[
        place_machine::scenarios,
        launching::scenarios,
        starts::scenarios,
        start_integrity::scenarios,
        kind_sources::scenarios,
        host_queue::scenarios,
        agent_settings::scenarios,
        agent_modes::scenarios,
        agent_effort::scenarios,
        own_settings::scenarios,
        account_pools::scenarios,
        carried_conversations::scenarios,
        settling::scenarios,
        running_through::scenarios,
        stage_runs::scenarios,
        repeating_stages::scenarios,
        made_things::scenarios,
        batches::scenarios,
        caller_acts::scenarios,
        caller_waits::scenarios,
        answers::scenarios,
        messages::scenarios,
        held_state::scenarios,
        restart::scenarios,
        end_delivery::scenarios,
        role_waking::scenarios,
        standing_roles::scenarios,
        relay::scenarios,
        base_places::scenarios,
        hibernation::scenarios,
        open_sessions::scenarios,
        sessions::scenarios,
        streams::scenarios,
        labels::scenarios,
        stream_terminals::scenarios,
        open::scenarios,
        tidying::scenarios,
        places::scenarios,
        statecharts::scenarios,
        place_status::scenarios,
        place_line::scenarios,
        list::scenarios,
        host_layers::scenarios,
        telemetry::scenarios,
    ]);
    let mut named: Vec<&str> = areas.iter().map(|scenario| scenario.name).collect();
    let mut every: Vec<&str> = scenarios().iter().map(|scenario| scenario.name).collect();
    named.sort_unstable();
    every.sort_unstable();
    assert_eq!(
        named, every,
        "the areas' scenarios and every engine scenario"
    );
}
