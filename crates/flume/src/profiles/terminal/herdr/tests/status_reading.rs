//! What one status reads of herdr: over the workspaces flume holds
//! records of, one `tab list` and one `pane list` on each server, none
//! naming a workspace, and each record file of a tab or a workspace once.
//! The profile runs under the core over a stand-in herdr that logs each
//! call (status-reads-each-fact-where-it-lives-and-changes-nothing).

use super::super::super::common::reads;
use super::hand_off::Through;
use super::*;
use flume_conformance::engine::world::{launch, launched, World, REPOSITORY};
use flume_core::{Engine, HostStatus, PlaceStatus};
use flume_seams::Launch;

/// The profile's own server.
const OWN: &str = "/run/h.sock";
const OTHER: &str = "/run/other.sock";

/// A stand-in herdr's one server: its tabs and its panes, each by its
/// workspace and its id, or a refusal of every call.
#[derive(Clone, Default)]
struct Standing {
    tabs: Vec<(String, String)>,
    panes: Vec<(String, String)>,
    refuses: bool,
}

/// Each part of `parts` in the workspace asked, or in any where none is,
/// as herdr lists it under `key`; refused where herdr has no such
/// workspace, as herdr 0.9.5 refuses it.
fn listing(
    server: &Standing,
    parts: &[(String, String)],
    key: &str,
    workspace: Option<&str>,
) -> Answer {
    let has = |id: &str| server.tabs.iter().any(|(workspace, _)| workspace == id);
    if workspace.is_some_and(|id| !has(id)) {
        return printed(json!({
            "error": { "code": "workspace_not_found", "message": "no such workspace" }
        }));
    }
    let listed: Vec<Value> = parts
        .iter()
        .filter(|(within, _)| workspace.is_none_or(|id| id == within))
        .map(|(within, id)| json!({ "workspace_id": within, format!("{key}_id"): id }))
        .collect();
    printed(json!({ "result": { format!("{key}s"): listed } }))
}

/// The profile over a stand-in herdr of `servers`, by their sockets.
fn over_servers(
    name: &str,
    servers: BTreeMap<PathBuf, Standing>,
) -> (Herdr, Arc<Answers>, PathBuf) {
    over_answers(name, move |call| {
        let server = call.socket.and_then(|socket| servers.get(socket));
        let Some(server) = server.filter(|server| !server.refuses) else {
            return printed(json!({
                "error": { "code": "server_not_running", "message": "no server" }
            }));
        };
        match call.args {
            ["tab", "list"] => listing(server, &server.tabs, "tab", None),
            ["tab", "list", "--workspace", id] => listing(server, &server.tabs, "tab", Some(id)),
            ["pane", "list"] => listing(server, &server.panes, "pane", None),
            ["pane", "list", "--workspace", id] => listing(server, &server.panes, "pane", Some(id)),
            ["pane", "get", id, ..] => printed(json!({
                "result": { "pane": { "pane_id": id, "agent": "amp", "agent_status": "idle" } }
            })),
            _ => printed(json!({ "result": {} })),
        }
    })
}

/// A record of the workspace `id` on `socket`, of `base`.
fn workspace(herdr: &Herdr, socket: &str, id: &str, base: &str) {
    let of = PlaceRef {
        repository: REPOSITORY.into(),
        base: base.into(),
        ..place()
    };
    write_json(
        &herdr.workspace_record(&of, Path::new(socket)),
        &json!({
            "workspace": id, "socket": socket, "repository": REPOSITORY, "base": base,
            "label": format!("r {base}"),
        }),
    )
    .expect("the workspace's record");
}

/// A record of the tab `id` on `socket`, of the place at `location`.
fn tab(herdr: &Herdr, socket: &str, id: &str, location: &str) {
    write_json(
        &herdr.tab_record(location, Path::new(socket)),
        &json!({ "tab": id, "socket": socket, "place": location }),
    )
    .expect("the tab's record");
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

fn pairs(parts: &[(&str, &str)]) -> Vec<(String, String)> {
    parts
        .iter()
        .map(|(workspace, id)| (workspace.to_string(), id.to_string()))
        .collect()
}

/// A server that holds `w1` with a live place's tab and `w2` with a tab
/// of no place, a person's pane in each.
fn two_standing() -> Standing {
    Standing {
        tabs: pairs(&[("w1", "w1:t1"), ("w2", "w2:t1")]),
        panes: pairs(&[("w1", "w1:p1"), ("w2", "w2:p1"), ("w2", "w2:p2")]),
        refuses: false,
    }
}

const HELD: &str = "the workspace r b2 (w2), held by the pane w2:p1, w2:p2 flume did not open";

#[test]
fn one_status_lists_a_servers_tabs_and_panes_once_for_60_workspaces() {
    // 60 records of one server's workspaces: 58 of workspaces herdr no
    // longer has, one with a live place's tab, and one with none and two
    // panes flume did not open, which both parts of status name.
    let (herdr, answers, scratch) = over_servers(
        "status-sixty",
        BTreeMap::from([(PathBuf::from(OWN), two_standing())]),
    );
    for n in 1..=60 {
        workspace(&herdr, OWN, &format!("w{n}"), &format!("b{n}"));
    }
    tab(&herdr, OWN, "w1:t1", "/r/places/fix--live");
    let (_, host) = status(&World::new(), &herdr);
    assert_eq!(host.terminal_kept, vec![HELD.to_string()]);
    assert_eq!(host.terminals.len(), 1);
    assert_eq!(host.terminals[0].kept, host.terminal_kept);
    assert_eq!(
        listings(&answers),
        vec![
            format!("tab list HERDR_SOCKET_PATH={OWN}"),
            format!("pane list HERDR_SOCKET_PATH={OWN}"),
        ]
    );
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_server_that_refuses_names_nothing_and_the_others_workspace_is_named() {
    let refusing = Standing {
        refuses: true,
        ..two_standing()
    };
    let (herdr, answers, scratch) = over_servers(
        "status-refusing",
        BTreeMap::from([
            (PathBuf::from(OWN), refusing),
            (PathBuf::from(OTHER), two_standing()),
        ]),
    );
    for socket in [OWN, OTHER] {
        workspace(&herdr, socket, "w2", "b2");
    }
    let (_, host) = status(&World::new(), &herdr);
    assert_eq!(host.terminal_kept, vec![HELD.to_string()]);
    assert_eq!(
        listings(&answers),
        vec![
            format!("tab list HERDR_SOCKET_PATH={OWN}"),
            format!("tab list HERDR_SOCKET_PATH={OTHER}"),
            format!("pane list HERDR_SOCKET_PATH={OTHER}"),
        ]
    );
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_status_with_no_workspace_recorded_lists_nothing() {
    let (herdr, answers, scratch) = over_servers(
        "status-none",
        BTreeMap::from([(PathBuf::from(OWN), two_standing())]),
    );
    let (_, host) = status(&World::new(), &herdr);
    assert_eq!(host.terminal_kept, Vec::<String>::new());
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
    let (herdr, _, scratch) = over_servers(
        "status-records",
        sockets
            .iter()
            .map(|socket| (PathBuf::from(socket), Standing::default()))
            .collect(),
    );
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
    let records = scratch.join("records");
    reads::taken(&records);
    let (places, host) = status(&world, &herdr);
    let read: BTreeMap<PathBuf, usize> = reads::taken(&records)
        .into_iter()
        .filter(|(path, _)| path.parent() != Some(records.as_path()))
        .collect();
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
