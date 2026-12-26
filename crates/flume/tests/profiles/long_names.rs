//! A place whose name holds a ticket's number, end to end. Such a name with
//! capitals and a digit has the look of a secret and is none, in the address
//! of the place's agent among the rest.

use super::*;

/// The first text under `key` anywhere in `value`.
fn under<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    match value {
        Value::Object(fields) => fields
            .get(key)
            .and_then(Value::as_str)
            .or_else(|| fields.values().find_map(|value| under(value, key))),
        Value::Array(items) => items.iter().find_map(|value| under(value, key)),
        _ => None,
    }
}

#[test]
fn a_place_with_a_tickets_number_in_its_name_runs_to_its_end() {
    let host = Host::new("ticket");
    let repository = repository("ticket", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let short = "change--Upgrade-the-parser-to-v2-0";
    let took = |words: &[&str], env: &[(&str, &str)]| {
        let ran = host.stand_in(dir, words, env);
        assert_eq!(ran.code, 0, "{words:?}: {}", ran.text);
        ran
    };
    let name = short.strip_prefix("change--").expect("its name");
    took(
        &[
            "launch", "--kind", "change", "--name", name, "--kinds", &kinds, "--json",
        ],
        &[],
    );
    let place = host.place_of(&repository, short);
    let status = took(&["status", &place, "--json"], &[]).json();
    let address = under(&status, "agent_address").expect("its agent's address");
    assert!(address.starts_with(&format!("place/{short}/")), "{address}");

    // Its agent stops short, and is answered by the agent of a place, whose
    // address the event of the answer holds.
    let held = held_of(&host, &place);
    let start: StartHeld =
        serde_json::from_value(held["stages"][0]["start"].clone()).expect("a start");
    let agent = start.identity.to_string();
    took(
        &["needs", "Which base does it land on?", "--json"],
        &[
            ("FLUME_AGENT", agent.as_str()),
            ("FLUME_SECRET", start.secret.0.as_str()),
        ],
    );
    host.end_agent(&place, "construct", 1);
    let key = "stage/construct/1/ended-short";
    took(
        &[
            "retry",
            short,
            "--stage",
            "construct",
            "--answers",
            key,
            "--words",
            "main",
            "--json",
        ],
        &[("FLUME_RECIPIENT", address)],
    );

    host.end_agent(&place, "construct", 2);
    took(&["drop", short, "--force", "--json"], &[]);
}
