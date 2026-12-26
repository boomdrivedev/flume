//! What one status reads of herdr: each record of a tab or a
//! workspace once, whatever it shows, and no listing of herdr's, since what
//! a tidy kept is named from the records. The profile runs under the core
//! over a stand-in herdr that logs each call
//! (status-reads-each-fact-where-it-lives-and-changes-nothing,
//! an-agent-lives-until-its-machine-sends-its-exit).

use super::hand_off::Through;
use super::*;
use flume_conformance::engine::world::{launch, launched, World, REPOSITORY};
use flume_core::{Engine, HostStatus, PlaceStatus};
use flume_seams::Launch;

/// The profile's own server.
const OWN: &str = "/run/h.sock";
const OTHER: &str = "/run/other.sock";

/// The profile over a stand-in herdr whose every agent is idle, and its
/// records.
fn over_idle(name: &str) -> (Herdr, Arc<Answers>, PathBuf, Arc<FakeTerminalRecords>) {
    let (herdr, answers, scratch) = over_answers(name, |call| match call.args {
        ["pane", "get", id, ..] => printed(json!({
            "result": { "pane": { "pane_id": id, "agent": "amp", "agent_status": "idle" } }
        })),
        _ => printed(json!({ "result": {} })),
    });
    let records = Arc::new(FakeTerminalRecords::default());
    let herdr = Herdr {
        records: Records(records.clone()),
        ..herdr
    };
    (herdr, answers, scratch, records)
}

/// A record of the workspace `id` on `socket`, of `base`.
fn workspace(herdr: &Herdr, socket: &str, id: &str, base: &str) {
    let of = PlaceRef {
        repository: REPOSITORY.into(),
        base: base.into(),
        ..place()
    };
    record(
        herdr,
        &herdr.workspace_key(&of, Path::new(socket)),
        json!({
            "workspace": id, "socket": socket, "repository": REPOSITORY, "base": base,
            "label": format!("r {base}"),
        }),
    );
}

/// A record of the tab `id` on `socket`, of the place at `location`.
fn tab(herdr: &Herdr, socket: &str, id: &str, location: &str) {
    record(
        herdr,
        &herdr.tab_key(location, Path::new(socket)),
        json!({ "tab": id, "socket": socket, "place": location }),
    );
}

/// A status of every place of `world`, its one terminal `herdr`.
fn status(world: &World, herdr: &Herdr) -> (Vec<PlaceStatus>, HostStatus) {
    let terminal: Arc<dyn Terminal> = Arc::new(herdr.clone());
    let engine = Engine::new(
        Arc::new(Through {
            fakes: world.resolver.clone(),
            terminal: terminal.clone(),
        }),
        terminal,
        world.store.clone(),
        world.drives.clone(),
        world.history.clone(),
        world.host.clone(),
        world.defaults.clone(),
    )
    .with_fetcher(world.fetcher.clone());
    match engine.status(None) {
        flume_core::Answer::Status { places, host, .. } => (places, host),
        other => panic!("status answered {other:?}"),
    }
}

/// The listings asked of the stand-in, in order.
fn listings(answers: &Answers) -> Vec<String> {
    answers
        .relay_calls()
        .into_iter()
        .filter(|call| call.starts_with("tab list") || call.starts_with("pane list"))
        .collect()
}

/// The record of the workspace of `base` on `socket` marked as a tidy marks
/// one it kept, with `words`.
fn tidied(herdr: &Herdr, socket: &str, base: &str, words: &str) {
    let of = PlaceRef {
        repository: REPOSITORY.into(),
        base: base.into(),
        ..place()
    };
    let record = herdr
        .base_records(&of)
        .expect("the records")
        .into_iter()
        .find(|record| record.socket == Path::new(socket))
        .expect("the workspace's record");
    herdr.mark_kept(&record, Some(words));
}

#[test]
fn one_status_names_what_tidies_kept_of_60_workspaces_and_lists_nothing() {
    // 60 workspaces recorded on each of two servers, one on each kept by a
    // tidy: both parts of status name the two, and no server is asked for
    // its tabs or its panes.
    let (herdr, answers, scratch, _) = over_idle("status-sixty");
    for socket in [OWN, OTHER] {
        for n in 1..=60 {
            workspace(&herdr, socket, &format!("w{n}"), &format!("b{n}"));
        }
    }
    let held =
        |id: &str| format!("the workspace r b2 (w2), held by the pane {id} flume did not open");
    tidied(&herdr, OWN, "b2", &held("w2:p1"));
    tidied(&herdr, OTHER, "b2", &held("w2:p2"));
    let (_, host) = status(&World::new(), &herdr);
    let mut named = host.terminal_kept.clone();
    named.sort();
    assert_eq!(named, vec![held("w2:p1"), held("w2:p2")]);
    assert_eq!(host.terminals.len(), 1);
    assert_eq!(host.terminals[0].kept, host.terminal_kept);
    assert_eq!(listings(&answers), Vec::<String>::new());
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn one_status_reads_each_record_of_a_tab_or_a_workspace_once() {
    // 20 live places, each on a base of its own that five servers hold a
    // workspace of: 100 bases shown, over 100 records of tabs and 100 of
    // workspaces. Each place's tab and each base's workspaces show as the
    // records name them.
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").expect("main");
    let sockets: Vec<String> = (0..5).map(|n| format!("/run/s{n}.sock")).collect();
    let (herdr, _, scratch, records) = over_idle("status-records");
    for n in 0..20 {
        let (name, base) = (format!("p{n}"), format!("b{n}"));
        world.git.set_branch(REPOSITORY, &base, &main);
        launched(&world.engine.launch(&Launch {
            base: base.clone(),
            ..launch("fix", &name, Some("x"))
        }))
        .expect("the fix launched");
        let location = World::id("fix", &name).to_string();
        for (s, socket) in sockets.iter().enumerate() {
            workspace(&herdr, socket, &format!("w{n}s{s}"), &base);
            tab(&herdr, socket, &format!("w{n}s{s}:t1"), &location);
        }
    }
    records.log.clear();
    let (places, host) = status(&world, &herdr);
    let mut read: BTreeMap<String, usize> = BTreeMap::new();
    for call in records.log.of("read") {
        if !call.contains(AGENTS) {
            *read.entry(call).or_default() += 1;
        }
    }
    assert_eq!(read.len(), 200, "the records read");
    assert!(
        read.values().all(|times| *times == 1),
        "a record was read more than once: {read:?}"
    );
    assert_eq!((places.len(), host.bases.len()), (20, 100));
    let mut shown: Vec<Option<String>> = host.bases.into_iter().map(|base| base.shown_at).collect();
    shown.sort();
    shown.dedup();
    assert_eq!(shown.len(), 100, "each workspace shown once: {shown:?}");
    for status in places {
        let clues = status.clues.expect("a live place's clues");
        let n = status.name.trim_start_matches('p').to_string();
        let tab = clues.shown_at.place.expect("the place's tab");
        assert!(tab.starts_with(&format!("herdr:w{n}s")), "{n}: {tab}");
        assert_eq!((clues.shown_at.base, clues.shown_at.bases), (None, vec![]));
    }
    let _ = fs::remove_dir_all(scratch);
}
