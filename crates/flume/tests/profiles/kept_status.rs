//! The status that flume host keeps in parts, asked over its socket: the
//! engine runs over the fakes, and the stores' slots, the core calls, the
//! keeper and the socket are flume host's own
//! (flume-host-answers-status-from-the-status-it-keeps).

use crate::common::resident::user_scratch;
use flume::commands::Build;
use flume::host::repositories::Repositories;
use flume::resident::Opened;
use flume::served::{bind, read_core, serve, status_at, Asked, CoreReads};
use flume_conformance::engine::world::{kind, launch, launched, stage, World, CALLER, REPOSITORY};
use flume_core::Engine;
use flume_seams::{
    Binding, BindingHeld, Deliverable, DriveStores as _, Event, HeldFrom, Launch, PlaceId,
    LOCAL_DRIVE,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use weir_resident::kit::{self, Kit, Setup};

/// flume host over the fakes of a world, serving status on its socket.
struct Host {
    kit: Kit,
    world: Arc<World>,
    opened: Arc<Opened>,
    build: Build,
    socket: PathBuf,
}

impl Host {
    /// It holds the world's stores open, so each commit of an act goes
    /// through its slots, as flume host's do.
    fn serving(kit: Kit, world: World) -> Host {
        let world = Arc::new(world);
        let opened = Arc::new(Opened::default());
        opened.fill_host(world.drives.host());
        opened.fill(LOCAL_DRIVE, Ok(world.drives.local()));
        let of = world.clone();
        let build = opened.cores(Arc::new(move || Ok(of.engine())));
        let tasks = kit.tasks().scope();
        let (store_asks, _) = tokio::sync::mpsc::unbounded_channel();
        let reads = CoreReads::with_store(build.clone(), tasks.clone(), store_asks, opened.clone());
        let socket = user_scratch().join("host.sock");
        let listener = bind(&socket).expect("the socket");
        let given = Arc::new(Repositories::over(opened.host_records()).0);
        let (changes, serving) = (opened.changes().clone(), tasks.clone());
        tasks.spawn(move |_| async move {
            let say: flume::resident::Say = Arc::new(|_: &str| {});
            serve(listener, Arc::new(reads), given, changes, &serving, say).await;
        });
        Host {
            kit,
            world,
            opened,
            build,
            socket,
        }
    }

    /// Runs `act` on a core of flume host's.
    async fn act<T: Send + 'static>(&self, act: impl FnOnce(&Engine) -> T + Send + 'static) -> T {
        let build = self.build.clone();
        let tasks = self.kit.tasks();
        tasks.core(move |_| act(&build().expect("a core"))).await
    }

    /// The status that flume host answers, and the one that one whole read of
    /// the core gives at this moment.
    async fn both(&self, asked: Asked) -> (Value, Value) {
        let (socket, build) = (self.socket.clone(), self.build.clone());
        let read = self.kit.tasks().core(move |_| {
            let served = status_at(&socket, &asked).expect("the status");
            (served, read_core(&*build, &asked))
        });
        let (served, whole) = read.await;
        let value = |text: &str| serde_json::from_str(text).expect("a status's JSON");
        (value(&served), value(&whole))
    }

    /// Each form of ask, after `what`, equals one whole read.
    async fn equals_a_whole_read(&self, what: &str, one: &PlaceId, named: &[&str]) -> Value {
        let every = self.both(Asked::default()).await;
        let lines = Asked {
            line: true,
            ..Asked::default()
        };
        let with = Asked {
            repositories: named.iter().map(|of| of.to_string()).collect(),
            ..Asked::default()
        };
        let line = Asked {
            place: Some(one.0.clone()),
            line: true,
            ..Asked::default()
        };
        for asked in [lines, with, line] {
            let form = format!("{asked:?}");
            let (served, whole) = self.both(asked).await;
            assert_eq!(served, whole, "after {what}: {form}");
        }
        assert_eq!(every.0, every.1, "after {what}: every place");
        // The core's own status of one place reads the held state alone of
        // each other, so its host's part is that of a read of every place.
        let of_one = Asked {
            place: Some(one.0.clone()),
            ..Asked::default()
        };
        let (served, mut whole) = self.both(of_one).await;
        if whole.get("status").is_some() {
            whole["status"]["host"] = every.1["status"]["host"].clone();
        }
        assert_eq!(served, whole, "after {what}: one place");
        every.0
    }

    fn end(self) {
        let folder = self.socket.parent().expect("the socket's folder");
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// The world's merge queue, change and place, as a repository binds them.
fn bound() -> Binding {
    Binding {
        place: Some("trees".into()),
        change: Some("plans".into()),
        merge_queue: Some("queue".into()),
        claims: None,
    }
}

/// A repository of the world on `main`, whose binding is held at its head.
fn repository(world: &World, at: &str) {
    if at != REPOSITORY {
        world.git.init(at, "main");
        world.kinds.set_binding(at, bound());
    }
    let head = world.git.branch_head(at, "main").expect("a head");
    let held = BindingHeld::Read {
        branch: "main".into(),
        revision: head,
        from: HeldFrom::Local,
        declaration: None,
        binding: bound(),
    };
    world.kinds.set_binding_held(at, held);
}

/// The scenario "A document put together".
#[test]
fn the_document_from_the_parts_is_the_whole_reads() {
    kit::run(Setup::default(), |kit| async move {
        const OTHER: &str = "/other";
        let world = World::new();
        let code = stage("code", Some(Deliverable::Commits), "Do {{name}}");
        let kinds = vec![kind("fix", true, vec![code]), kind("bolt", true, vec![])];
        world.kinds.set_kinds(REPOSITORY, kinds);
        for at in [REPOSITORY, OTHER] {
            repository(&world, at);
        }
        let one = launched(&world.engine.launch(&launch("fix", "one", Some("x"))));
        let one = one.expect("the fix's launch").place;
        let bolt = launched(&world.engine.launch(&launch("bolt", "spring", None)));
        let bolt = bolt.expect("the bolt's launch");
        let host = Host::serving(kit, world);
        let named = [OTHER, REPOSITORY];
        let places = |document: &Value| -> usize {
            let places = document["status"]["places"].as_array();
            places.expect("the places").len()
        };
        let first = host.equals_a_whole_read("the start", &one, &named).await;
        assert_eq!(places(&first), 2);

        let place = one.clone();
        let changed = host.act(move |core| core.priority(&place, 5).refusal().map(str::to_string));
        assert_eq!(changed.await, None);
        let after = host.equals_a_whole_read("a change", &one, &named).await;
        assert!(after.to_string().contains(r#""priority":5"#), "{after}");

        let next = Launch {
            base: bolt.branch.clone(),
            ..launch("fix", "two", Some("y"))
        };
        let two = host.act(move |core| launched(&core.launch(&next)));
        let two = two.await.expect("the launch on the bolt").place;
        let after = host.equals_a_whole_read("a launch", &two, &named).await;
        assert_eq!(places(&after), 3);
        host.equals_a_whole_read("a launch", &bolt.place, &named)
            .await;

        let place = two.clone();
        let dropped = host.act(move |core| core.drop_place(&place, true).refusal().is_none());
        assert!(dropped.await, "the drop");
        let tidied = host.equals_a_whole_read("a tidy", &two, &named).await;
        assert_ne!(tidied, after, "the tidy shows");

        host.act(|core| core.inbox(CALLER, None, true)).await;
        let confirmed = host.equals_a_whole_read("a confirm", &two, &named).await;
        assert_ne!(confirmed, tidied, "the confirm shows");

        let watched = host.act(|core| {
            let begun = core.begin_watch(60, None).expect("a watch");
            core.end_watch_settle(&begun);
        });
        watched.await;
        let kept = host
            .equals_a_whole_read("a host's change", &one, &named)
            .await;
        assert_ne!(kept["status"]["host"], confirmed["status"]["host"]);
        host.end();
    });
}

/// The next line of flume host's on `lines`.
async fn line(lines: &mut Lines<BufReader<UnixStream>>) -> Value {
    let line = lines.next_line().await.expect("a line read");
    serde_json::from_str(&line.expect("a line")).expect("the line's JSON")
}

/// A client of `socket` that asked `ask`, past its hello.
async fn client(socket: &Path, ask: &Value) -> Lines<BufReader<UnixStream>> {
    let mut stream = UnixStream::connect(socket).await.expect("connected");
    let asks = format!("{{\"hello\":\"test/1\"}}\n{ask}\n");
    stream.write_all(asks.as_bytes()).await.expect("the ask");
    let mut lines = BufReader::new(stream).lines();
    line(&mut lines).await;
    lines
}

/// The scenario "One place of 200 changes". It counts reads, and asserts no
/// time.
#[test]
fn one_changed_place_of_200_is_the_one_place_read() {
    kit::run(Setup::default(), |kit| async move {
        let world = World::new();
        let named: Vec<String> = (0..30).map(|n| format!("/r{n:02}")).collect();
        for at in &named {
            repository(&world, at);
        }
        // No launch settles the places before it, which nothing here reads.
        world.keep_watch();
        let mut places = vec![];
        for n in 0..200 {
            let next = Launch {
                repository: named[n % 30].clone(),
                ..launch("fix", &format!("n{n:03}"), Some("x"))
            };
            let made = launched(&world.engine.launch(&next));
            places.push(made.expect("the launch").place);
        }
        let changed = places[77].clone();
        let of = named[77 % 30].clone();
        // One change through flume's own act, whose event the test's commit
        // follows with another priority, so that no act reads beside it.
        assert_eq!(world.engine.priority(&changed, 4).refusal(), None);
        let events = world.drives.local().events();
        let event = events
            .iter()
            .rfind(|event| event.name().ends_with("PlacePriorityChanged"));
        let event = event.expect("the change of the priority");
        let mut args = event.args();
        args["priority"] = json!(7);
        let event = Event::read(event.name(), args).expect("the event");
        let id = event.place().expect("its place").to_string();

        let host = Host::serving(kit, world);
        let ask = json!({"ask": "subscribe", "repositories": named});
        let mut lines = client(&host.socket, &ask).await;
        let shown = |document: &Value| -> Option<i64> {
            let status = &document["document"]["status"];
            assert_eq!(status["places"].as_array().map(Vec::len), Some(200));
            assert_eq!(status["repositories"].as_array().map(Vec::len), Some(30));
            let mut places = status["places"].as_array()?.iter();
            places.find(|place| place["place"] == changed.0)?["priority"].as_i64()
        };
        assert_eq!(shown(&line(&mut lines).await), Some(4));

        let world = &host.world;
        let (local, own) = (world.drives.local(), world.drives.host());
        let logs = [
            ("place", &world.place.log),
            ("history", &world.history.log),
            ("change", &world.change.log),
            ("agent", &world.agent.log),
            ("terminal", &world.terminal.log),
            ("kinds", &world.kinds.log),
            ("queue", &world.queue.log),
            ("fetcher", &world.fetcher.log),
            ("drive", &local.log),
            ("host", &own.log),
        ];
        for (_, log) in &logs {
            log.clear();
        }
        let store = host.opened.store(LOCAL_DRIVE);
        let committed = host.kit.tasks().core(move |_| store.commit(&[event]));
        assert_eq!(committed.await, Ok(1));
        let sent = tokio::time::timeout(Duration::from_secs(60), line(&mut lines)).await;
        assert_eq!(shown(&sent.expect("the change's document")), Some(7));

        let of_place = |log: &str| {
            let (_, log) = logs.iter().find(|(name, _)| *name == log).expect("a log");
            log.calls()
        };
        // The host's part takes the life of every start from what the start's
        // watch, which is held, has heard. That is no read of its place.
        let of_a_watch = |call: &str| call.starts_with("heard ");
        let flat = changed.0.rsplit('/').next().expect("its folder");
        for (name, log) in &logs {
            let others: Vec<String> = log
                .calls()
                .into_iter()
                .filter(|call| !of_a_watch(call))
                .filter(|call| {
                    places.iter().any(|place| {
                        let other = place.0.rsplit('/').next().expect("its folder");
                        other != flat && call.contains(other.trim_start_matches("fix--"))
                    })
                })
                .collect();
            assert_eq!(others, Vec::<String>::new(), "{name}: other places");
        }
        let reads = of_place("drive");
        let own_events = format!("events_of {id}");
        let of_places = reads.iter().filter(|call| call.starts_with("events_of"));
        assert_eq!(of_places.collect::<Vec<_>>(), [&own_events], "{reads:?}");
        assert_eq!(of_place("kinds"), Vec::<String>::new(), "no part is opened");
        let asks = of_place("queue");
        assert!(!asks.is_empty(), "its merge queue is asked");
        assert!(asks.iter().all(|call| call.contains(&of)), "{asks:?}");
        let refs = of_place("history");
        assert!(refs.iter().all(|call| call.contains(&of)), "{refs:?}");
        host.end();
    });
}
