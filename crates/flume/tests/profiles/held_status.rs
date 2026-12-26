//! A status that flume host answers over its socket while an act of the
//! place and a settle of it are both held: the engine runs over the fakes,
//! with the place's files on a scratch folder, and the core calls and the
//! socket are flume host's own.

use crate::common::{resident::user_scratch, Scratch};
use flume::commands::Build;
use flume::host::repositories::Repositories;
use flume::messages::{leave, Message, Said, MESSAGES};
use flume::profiles::agent::claude::{hook::Word, record::Started, Claude};
use flume::profiles::store::state_dir::StateDir;
use flume::resident::{Opened, BLOCKING};
use flume::served::{bind, serve, settle_at, status_at, Asked, CoreReads, Settling};
use flume_conformance::engine::world::{kind, launch, launched, stage, World, REPOSITORY};
use flume_core::{Defaults, Engine, HeldStates};
use flume_seams::{Deliverable, Host as _, PlaceId, Settings};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use weir_resident::tasks::Tasks;

/// The longest that the test waits for what it waits on.
const WITHIN: Duration = Duration::from_secs(20);

/// The builder of flume host's cores over the fakes of `world`, with each
/// place's files under `scratch`. Each core has flume host's one memory of
/// the places, which alone says that the command that makes one still lives.
fn cores(world: &Arc<World>, scratch: &Scratch) -> Build {
    let (world, state) = (world.clone(), scratch.path("state/flume"));
    let states = Arc::new(HeldStates::default());
    Arc::new(move || {
        Ok(Engine::new(
            world.resolver.clone(),
            world.terminal.clone(),
            Arc::new(StateDir::at(&state)),
            world.drives.clone(),
            world.history.clone(),
            world.host.clone(),
            Defaults {
                settings: Settings {
                    program: Some("claude".into()),
                    ..world.defaults.settings.clone()
                },
                ..world.defaults.clone()
            },
        )
        .with_fetcher(world.fetcher.clone())
        .with_held_states(states.clone()))
    })
}

/// The status of `place` that flume host on `socket` answers, asked as a
/// command asks it. It fails where no answer comes within [`WITHIN`].
async fn status_of(socket: &Path, place: &PlaceId) -> Value {
    let socket = socket.to_path_buf();
    let asked = Asked {
        place: Some(place.0.clone()),
        ..Asked::default()
    };
    let read = tokio::task::spawn_blocking(move || status_at(&socket, &asked));
    let document = tokio::time::timeout(WITHIN, read)
        .await
        .expect("a status waits for an act or for a settle")
        .expect("the ask ran")
        .expect("the status");
    let answer: Value = serde_json::from_str(&document).expect("the status's JSON");
    answer["status"]["places"][0].clone()
}

/// The files that stand in `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

/// settling's "A message that stands when a status is asked": the open of
/// the place's agent and a settle of the place are both held, and an agent's
/// started ack is left that no file event told of. The status holds the ack,
/// and comes while both are still held.
#[test]
fn a_status_ask_takes_in_each_message_that_stands() {
    // The runtime stands first, so it ends last: a test that fails lets the
    // held calls go before it.
    let runtime = weir_resident::tasks::runtime(BLOCKING).expect("flume host's runtime");
    let scratch = Scratch::new("held-status");
    let sockets = user_scratch();
    let socket = sockets.join("host.sock");
    std::fs::create_dir_all(scratch.path("bin")).expect("the scratch bin");
    std::fs::write(scratch.path("bin/claude"), "the agent's program\n").expect("the program");
    let world = Arc::new(World::new());
    let prompt = "Do the work of {{name}}. To stop short: {{needs}}";
    let code = stage("code", Some(Deliverable::Commits), prompt);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("fix", false, vec![code])]);
    let agent = Claude::new(&scratch.path("data"), &scratch.path("bin/flume"));
    world.resolver.bind_agent("claude", Arc::new(agent));
    let build = cores(&world, &scratch);
    let id = World::id("fix", "one");
    let folder = build().expect("a core").place_folder(&id);

    // The terminal's open of the agent is held: an act that is not ended.
    let (opening, opens) = mpsc::channel::<()>();
    let (let_open, may_open) = mpsc::channel::<()>();
    world.terminal.before_next_open(move || {
        let _ = opening.send(());
        let _ = may_open.recv();
    });
    let launching = {
        let build = build.clone();
        std::thread::spawn(move || {
            let core = build().expect("a core");
            launched(&core.launch(&launch("fix", "one", Some("x")))).map(drop)
        })
    };
    opens.recv_timeout(WITHIN).expect("the agent's open");

    // The place's turn to settle is held, by this thread or by the launch.
    let (holding, holds) = mpsc::channel::<()>();
    let (let_settle, may_settle) = mpsc::channel::<()>();
    let holder = {
        let (host, id) = (world.host.clone(), id.clone());
        std::thread::spawn(move || {
            let _turn = host.settle_lock(&id, false);
            let _ = holding.send(());
            let _ = may_settle.recv();
        })
    };
    holds.recv_timeout(WITHIN).expect("the turn to settle");

    runtime.block_on(async {
        let tasks = Tasks::new();
        let (store_asks, _led) = tokio::sync::mpsc::unbounded_channel();
        let reads = CoreReads::with_store(
            build.clone(),
            tasks.clone(),
            store_asks,
            Arc::new(Opened::default()),
        )
        .stamping(&scratch.path("state/flume"));
        let records = Arc::new(flume_fakes::FakeDriveStore::default());
        let repositories = Arc::new(Repositories::over(records).0);
        let (_changed, following) = tokio::sync::watch::channel(0);
        let listener = bind(&socket).expect("the socket");
        let serving = tasks.clone();
        tasks.spawn(move |_| async move {
            let say: flume::resident::Say = Arc::new(|_: &str| {});
            serve(
                listener,
                Arc::new(reads),
                repositories,
                following,
                &serving,
                say,
            )
            .await;
        });

        let settling = Settling {
            place: id.0.clone(),
            on_quiet: false,
        };
        let asking = socket.clone();
        tokio::task::spawn_blocking(move || settle_at(&asking, &settling))
            .await
            .expect("the ask ran")
            .expect("the settle taken");
        let until = Instant::now() + WITHIN;
        while world.host.settles_waiting() == 0 {
            assert!(Instant::now() < until, "no settle waits for its turn");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let before = status_of(&socket, &id).await;
        assert_eq!(before["agent"]["started"], "no", "{before}");

        let said = Word::Started {
            started: Started {
                session_id: "4e3c05c8-51c4-4449-8577-4f7038e394bf".into(),
                source: "startup".into(),
                ..Started::default()
            },
            inbox: None,
        };
        let message = Message {
            agent: World::identity("fix", "one", "code", 1).to_string(),
            said: Said::Hook(serde_json::to_value(said).expect("the word as JSON")),
        };
        leave(&folder, &message).expect("the message left");
        let after = status_of(&socket, &id).await;
        assert_eq!(after["agent"]["started"], "yes", "{after}");
        assert!(!launching.is_finished(), "the agent's open ended first");
        assert_eq!(world.host.settles_waiting(), 1, "the settles that wait");
        let left = files(&Path::new(&folder).join(MESSAGES));
        assert!(left.is_empty(), "a message stands: {left:?}");

        drop(let_open);
        drop(let_settle);
        tasks.stop(WITHIN).await.expect("each task ended");
    });
    holder.join().expect("the turn to settle let go");
    let launch = launching.join().expect("the launch ran");
    launch.expect("the launch");
    let _ = std::fs::remove_dir_all(sockets);
}
