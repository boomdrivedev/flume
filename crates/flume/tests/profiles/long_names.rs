//! A place whose name holds a ticket's number, end to end. Such a name with
//! capitals and a digit has the look of a secret and is none, in the address
//! of the place's agent among the rest. And a name that no event could hold
//! in the host's configuration, which refuses only what uses it.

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

    // Its agent is sent a message by another such agent, which names a third
    // such place, and gets it whole with both addresses.
    let words = "look at change--Upgrade-the-parser-to-v3-1 first";
    let other = address.replace("v2-0", "v4-0");
    took(
        &["message", &place, words, "--json"],
        &[("FLUME_RECIPIENT", other.as_str())],
    );
    let inbox = took(&["inbox", "--recipient", address, "--json"], &[]);
    for said in [words, other.as_str(), address] {
        assert!(inbox.text.contains(said), "{said}: {}", inbox.text);
    }

    // A real token in the same words, beside such a name or in its place, is
    // refused, and neither the refusal nor the inbox has it.
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let named = "change--Upgrade-the-parser-to-v3-1";
    for held in [words.replace(named, &token), words.replace("first", &token)] {
        let sent = host.stand_in(
            dir,
            &["message", &place, &held, "--json"],
            &[("FLUME_RECIPIENT", other.as_str())],
        );
        assert_ne!(sent.code, 0, "{}", sent.text);
        assert!(sent.text.contains("hold a secret"), "{}", sent.text);
        assert!(!sent.text.contains(&token), "the refusal has the token");
    }
    let inbox = took(&["inbox", "--recipient", address, "--json"], &[]);
    assert!(!inbox.text.contains(&token), "the inbox has the token");
    host.end_agent(&place, "construct", 2);
    took(&["drop", short, "--force", "--json"], &[]);
}

/// One stream named by what no event could hold refuses its own launches and
/// says why in the status, and the rest of the configuration goes on.
#[test]
fn an_unfit_name_of_the_configuration_refuses_only_its_own() {
    let host = Host::new("unfit-name");
    host.configure(
        "[streams.work]\nsession = \"/tmp/a/session\"\n[streams.good]\nmax_agents = 2\n",
    );
    let repository = repository("unfit-name", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launch = |name: &str, stream: &str| {
        let words = [
            "launch", "--kind", "fix", "--name", name, "--kinds", &kinds, "--stream", stream,
            "--json",
        ];
        host.stand_in(dir, &words, &[])
    };
    let refused = launch("one", "work");
    assert_eq!(refused.code, 1, "{}", refused.text);
    assert!(
        refused.text.contains("streams.work.session"),
        "{}",
        refused.text
    );
    let taken = launch("two", "good");
    assert_eq!(taken.code, 0, "{}", taken.text);
    let status = host.stand_in(dir, &["status", "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    assert!(
        status.text.contains("streams.work.session"),
        "{}",
        status.text
    );
    // Who asks for a stop is named by its event, and by nothing unfit.
    let place = host.place_of(&repository, "fix--two");
    let stop = host.stand_in(
        dir,
        &["stop", &place, "--force", "--json"],
        &[("FLUME_RECIPIENT", "ops at /home/someone/ops")],
    );
    assert!(!stop.text.contains("$FLUME_RECIPIENT"), "{}", stop.text);
}

/// A word that is no secret and has the form of one.
const UNFIT: &str = "ghp_install_dependencies";

/// A kind whose stage no event could name refuses its own launches alone,
/// and the other kinds of its file are launched.
#[test]
fn a_kind_that_no_event_could_hold_refuses_only_its_own_launches() {
    let host = Host::new("unfit-kind");
    let repository = repository("unfit-kind", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let text = std::fs::read_to_string(&kinds).expect("the kinds");
    let (_, fix) = text.split_once("[kinds.fix]").expect("the kind fix");
    let unfit = format!("[kinds.fix]{fix}")
        .replace("kinds.fix", "kinds.install")
        .replace("branch = \"fix\"", "branch = \"install\"")
        .replace("name = \"code\"", &format!("name = \"{UNFIT}\""));
    std::fs::write(&kinds, format!("{text}\n{unfit}")).expect("the kinds");
    let launch = |kind: &str| {
        let words = [
            "launch", "--kind", kind, "--name", "one", "--kinds", &kinds, "--json",
        ];
        host.stand_in(dir, &words, &[])
    };
    let refused = launch("install");
    assert_eq!(refused.code, 1, "{}", refused.text);
    assert!(
        refused.text.contains("kinds.install") && refused.text.contains("looks like a secret"),
        "{}",
        refused.text
    );
    let taken = launch("fix");
    assert_eq!(taken.code, 0, "{}", taken.text);
}

/// A label that an event holds by another name finds its own share, so the
/// room that its stream reserves for it is its own.
#[test]
fn a_label_with_the_look_of_a_secret_starts_in_its_own_reserve() {
    let host = Host::new("unfit-label");
    host.configure(&format!(
        "[streams.work]\nmax_agents = 1\n[streams.work.labels.{UNFIT}]\nowed = 1\nreserved = 1\n\n[[selectors]]\nmatch = {{ kind = \"fix\" }}\nlabel = \"{UNFIT}\"\n"
    ));
    let repository = repository("unfit-label", None);
    let kinds = kinds_file(&host, false);
    let words = [
        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--stream", "work", "--json",
    ];
    let taken = host.stand_in(&repository.dir, &words, &[]);
    assert_eq!(taken.code, 0, "{}", taken.text);
    let held = held_of(&host, &host.place_of(&repository, "fix--one"));
    let start = &held["stages"][0]["start"];
    assert!(start.is_object(), "it waits for room: {}", held["stages"]);
    let label = start["label"]["name"].as_str().expect("its label");
    assert_ne!(label, UNFIT, "the event holds it by another name");
}
