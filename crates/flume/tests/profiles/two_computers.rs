//! Two users of one computer, who are two computers of a drive: each has
//! its own state, settings, data and clone, and each takes only the kinds
//! that its settings name
//! (a-launch-is-offered-only-to-hosts-that-can-take-it).

use super::*;
use crate::profiles::place_git_worktree::{equip_answer, stand_in_sluice};
use flume::profiles::{drive_store, host_store, OpenDrive};
use flume::resident::Opened;
use flume_core::{Engine, HeldStates};
use std::os::unix::fs::PermissionsExt as _;
use weir_resident::kit::Cloud;
use weir_resident::store::Folders;
use weir_resident::tasks::Tasks;

const DRIVE: &str = "drv-atlas";
/// The hosts' ids, in weir's form of one.
const DEPLOYS: &str = "hst-0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d";
const AGENTS: &str = "hst-0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a";
const WAITS: Duration = Duration::from_secs(60);

/// One user of the computer: its folders, its engine over its own store of
/// the drive, and what its merge queue was asked.
struct User {
    scratch: Scratch,
    /// The id that the cloud knows this user's host by.
    id: &'static str,
    engine: Arc<Engine>,
    drive: Arc<OpenDrive>,
    asked: PathBuf,
    clone: PathBuf,
}

impl User {
    /// The user whose host is `id`, attached to `cloud`, its settings'
    /// `[host] kinds` being `kinds`, with a clone of its own of `origin`.
    async fn new(
        id: &'static str,
        kinds: &str,
        cloud: &Cloud,
        origin: &Path,
        packages: &Path,
        tasks: &Tasks,
    ) -> User {
        let scratch = Scratch::new(id);
        let config = scratch.path("config/flume");
        std::fs::create_dir_all(config.join("sources")).expect("the settings' folder");
        for source in ["acme", "timber"] {
            std::fs::write(
                config.join(format!("sources/{source}.toml")),
                format!("kinds_dir = {:?}\n", packages.join(source)),
            )
            .expect("the source's file");
        }
        let clones = scratch.path("clones");
        let clone = clones.join("acme/atlas/atlas.git");
        let (from, to) = (origin.to_string_lossy(), clone.to_string_lossy());
        git(&scratch.root, &["clone", "--quiet", "--bare", &from, &to]);
        // What a clone of the origin records of it, which a bare one leaves out.
        let tracked = "refs/remotes/origin/main";
        git(&clone, &["update-ref", tracked, "main"]);
        git(
            &clone,
            &["symbolic-ref", "refs/remotes/origin/HEAD", tracked],
        );
        std::fs::write(
            config.join("config.toml"),
            format!("[host]\nclones = {clones:?}\nkinds = {kinds}\n"),
        )
        .expect("the settings");
        let read = HostConfig::read(&config.join("config.toml")).expect("the settings read");

        let folders = Folders {
            data: scratch.path("data/flume"),
            state: scratch.path("state/flume"),
        };
        for folder in [&folders.data, &folders.state, &scratch.path("home")] {
            std::fs::create_dir_all(folder).expect("the user's folder");
        }
        let attached = cloud.attached_drive(&scratch.root, id, DRIVE, &["flume"], id);
        let states = Arc::new(HeldStates::default());
        let opened = Arc::new(Opened::default());
        let drive = drive_store(
            &folders,
            DRIVE,
            Some(attached),
            tasks,
            states.live_secrets(),
        );
        let drive = Arc::new(drive.await.expect("the drive's store"));
        opened.fill(DRIVE, Ok(drive.clone()));
        let own = drive_store(&folders, LOCAL_DRIVE, None, tasks, states.live_secrets()).await;
        opened.fill(LOCAL_DRIVE, Ok(Arc::new(own.expect("the local store"))));
        let host = host_store(&folders, tasks, states.live_secrets()).await;
        opened.fill_host(Arc::new(host.expect("the host's own store")));

        let (path, asked) = stand_in_sluice(&scratch, &equip_answer(&[("toolchain", true)]), 0);
        let under = |folder: &str| scratch.path(folder).to_string_lossy().into_owned();
        let login: Vec<(String, String)> = [
            ("HOME", under("home")),
            ("PATH", path),
            ("XDG_CONFIG_HOME", under("config")),
            ("XDG_DATA_HOME", under("data")),
            ("XDG_STATE_HOME", under("state")),
        ]
        .map(|(name, value)| (name.to_string(), value))
        .to_vec();
        let calls = common::direct(&folders.state);
        let given: Vec<(&str, &str)> = login
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let profiles = BuiltIn::with_login(calls.clone(), &given).over(&folders.state);
        let resolver = Arc::new(NoSluiceHost(StandIn(profiles)));
        let engine = core_with(&folders.state, read, None, resolver, calls, Some(login))
            .expect("the user's core")
            .with_drives(opened)
            .with_held_states(states);
        User {
            scratch,
            id,
            engine: Arc::new(engine),
            drive,
            asked,
            clone,
        }
    }

    /// Looks at the drive's offers once, as flume host does at each change.
    async fn looks(&self) -> flume_core::OffersDecided {
        let (engine, id) = (self.engine.clone(), self.id);
        tokio::task::spawn_blocking(move || engine.decide_offers(DRIVE, id))
            .await
            .expect("the look ends")
            .expect("the offers read")
    }

    /// Each offer of the drive, as this user's store gives it.
    async fn offers(&self) -> Vec<flume_events::OfferFacts> {
        let drive = self.drive.clone();
        tokio::task::spawn_blocking(move || drive.offers())
            .await
            .expect("the read ends")
            .expect("the offers read")
    }

    /// Waits until this user's store holds the offer of `launch`.
    async fn holds(&self, launch: &str) {
        until(&format!("{} holds {launch}", self.id), async || {
            let offers = self.offers().await;
            offers.iter().any(|offer| offer.launch == launch)
        })
        .await;
    }

    /// What this computer has of the work `name`: the branches and worktrees
    /// of its clone, and the folders of its places.
    fn has_of(&self, name: &str) -> Vec<String> {
        let mut has: Vec<String> = [&["branch", "--list"][..], &["worktree", "list"][..]]
            .into_iter()
            .flat_map(|args| {
                let printed = git(&self.clone, args);
                printed.lines().map(str::to_string).collect::<Vec<_>>()
            })
            .collect();
        for places in std::fs::read_dir(self.scratch.path("data/flume/places"))
            .into_iter()
            .flatten()
        {
            let folder = places.expect("a repository's places").path();
            for place in std::fs::read_dir(folder).into_iter().flatten() {
                has.push(place.expect("a place").path().display().to_string());
            }
        }
        has.retain(|line| line.contains(name));
        has
    }

    /// What this user's merge queue was asked to do, a line for each call.
    fn asked(&self) -> String {
        std::fs::read_to_string(&self.asked).unwrap_or_default()
    }
}

/// The profiles of a user: the stand-ins, and in place of sluice host, which
/// no test's user runs, the stand-in queue's answers. The places are still
/// equipped and released by the `sluice` on the user's `PATH`.
struct NoSluiceHost(StandIn);

impl Resolver for NoSluiceHost {
    fn kinds(&self) -> Arc<dyn Kinds> {
        self.0.kinds()
    }
    fn place_profiles(&self) -> Vec<String> {
        self.0.place_profiles()
    }
    fn place(&self, repository: &str, binding: &Binding) -> Option<Arc<dyn Place>> {
        self.0.place(repository, binding)
    }
    fn change(&self, profile: &str) -> Option<Arc<dyn Change>> {
        self.0.change(profile)
    }
    fn merge_queue(&self, _: &str) -> Option<Arc<dyn MergeQueue>> {
        Some(Arc::new(StandInQueue))
    }
    fn claims(&self, profile: &str) -> Option<Arc<dyn ClaimStore>> {
        self.0.claims(profile)
    }
    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        self.0.agent(program)
    }
    fn terminal(&self, profile: &str) -> Option<Arc<dyn Terminal>> {
        self.0.terminal(profile)
    }
    fn terminal_profiles(&self) -> Vec<String> {
        self.0.terminal_profiles()
    }
    fn window(&self, profile: &str) -> Option<Arc<dyn Window>> {
        self.0.window(profile)
    }
    fn window_profiles(&self) -> Vec<String> {
        self.0.window_profiles()
    }
}

/// Waits until `holds`, or fails naming `what`.
async fn until(what: &str, mut holds: impl AsyncFnMut() -> bool) {
    let waits = async {
        while !holds().await {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    let ended = tokio::time::timeout(WAITS, waits).await;
    ended.unwrap_or_else(|_| panic!("not within {WAITS:?}: {what}"));
}

/// Writes the package of the command kind `name`, a deploy's, in
/// `kinds_dir`.
fn write_command_kind(kinds_dir: &Path, name: &str) {
    let dir = kinds_dir.join(format!("{name}@1"));
    std::fs::create_dir_all(dir.join("bin")).expect("the package's folder");
    std::fs::write(
        dir.join("kind.toml"),
        format!(
            r#"[kinds.{name}]
version = 1
title = "A {name}"

[kinds.{name}.regions.main]
initial = "work"

[kinds.{name}.regions.main.states.work]
machine = "command"
params = {{ command = ["bin/work"], policy = "manual" }}
transitions = [{{ when = {{ final = "passed" }}, to = "done" }}]

[kinds.{name}.regions.main.states.done]
final = true
"#
        ),
    )
    .expect("the package's declaration");
    let program = dir.join("bin/work");
    std::fs::write(&program, "#!/bin/sh\nexit 0\n").expect("the program");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the program made executable");
}

/// The bare origin that both users clone: its merge queue bound, its agents
/// the stand-in, and its lock recording every kind that no tool builds in,
/// so that nothing but a user's settings keeps a kind from it.
fn origin(packages: &Path) -> (Repository, PathBuf) {
    let repository = Repository::new("two-computers-origin");
    repository.write(
        ".config/flume.toml",
        &format!(
            "[profiles]\nplace = \"git-worktree\"\nmerge_queue = \"sluice\"\n\n[agents]\nprogram = \"{STAND_IN}\"\n"
        ),
    );
    repository.write(
        ".config/sluice.toml",
        "[tests]\nrunner = \"command\"\ncommand = \"true\"\n\n[branches.main]\n",
    );
    let lock: String = [("acme", "talk"), ("timber", "apply"), ("timber", "publish")]
        .into_iter()
        .map(|(source, name)| {
            let hash = hash_of(source, &packages.join(source), name, 1);
            format!("[[kinds]]\nkind = \"{source}/{name}@1\"\nhash = \"{hash}\"\n\n")
        })
        .collect();
    repository.write(".config/flume.lock", &lock);
    repository.commit("the binding and the lock");
    let bare = repository.bare_remote();
    (repository, bare)
}

/// launch-offers' "Two hosts of one drive on one computer".
#[test]
fn two_users_of_one_computer_share_a_drive_by_their_kinds() {
    let shared = Scratch::new("two-computers");
    let packages = shared.path("packages");
    write_package(&packages.join("acme"), "talk", 1, false, "Talk of");
    for name in ["publish", "apply"] {
        write_command_kind(&packages.join("timber"), name);
    }
    let (_repository, origin) = origin(&packages);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let cloud = Cloud::serve().await;
        let tasks = Tasks::new();
        let user = async |id, kinds| User::new(id, kinds, &cloud, &origin, &packages, &tasks).await;
        let deploys = user(
            DEPLOYS,
            r#"{ only = ["timber/publish@1", "timber/apply@1"] }"#,
        )
        .await;
        let agents = user(AGENTS, r#"{ except = ["timber/publish", "timber/apply"] }"#).await;

        let only = "this computer's settings take only timber/publish@1 and timber/apply@1";
        let except = "this computer's settings take no timber/publish or timber/apply";
        for (kind, name, takes, declines, words) in [
            ("flume/chore@4", "tidy-shelves", &agents, &deploys, only),
            ("acme/talk@1", "plan-shelves", &agents, &deploys, only),
            (
                "timber/publish@1",
                "publish-atlas",
                &deploys,
                &agents,
                except,
            ),
            ("timber/apply@1", "apply-atlas", &deploys, &agents, except),
        ] {
            let launch = format!("launch-{name}");
            cloud.write(
                "v10.LaunchOffered",
                json!({
                    "launch_id": launch,
                    "lease_number": 1,
                    "expires_at": rfc3339_of(now() + 3600),
                    "repository": "acme/atlas",
                    "kind": kind,
                    "name": name,
                    "brief": "Put the shelves in order.",
                    "base": "main",
                    "stream": null,
                    "priority": 0,
                    "intent": null,
                    "parameters": null,
                    "elaboration": null,
                    "host": null,
                    "saved": null,
                    "planned_work": null,
                }),
            );
            takes.holds(&launch).await;
            declines.holds(&launch).await;

            // The one that declines looks first, while no one has the offer.
            let asked = declines.asked();
            let decided = declines.looks().await;
            assert_eq!(
                decided.declined,
                [(launch.clone(), 1, flume_core::Lack::Kind)],
                "{kind}: {decided:?}"
            );
            assert!(decided.taken.is_empty(), "{kind}: {decided:?}");

            until(&format!("{} launches {kind}", takes.id), async || {
                let decided = takes.looks().await;
                let log = takes.scratch.path("state/flume/flume.log");
                let said = std::fs::read_to_string(log).unwrap_or_default();
                assert!(
                    decided.declined.is_empty()
                        && decided.refused.is_empty()
                        && decided.left.is_empty(),
                    "{kind}: {decided:?}: {said}"
                );
                !decided.launched.is_empty()
            })
            .await;

            // Both stores come to say the same of it.
            for of in [takes, declines] {
                until(
                    &format!("{} reads {kind}'s take and decline", of.id),
                    async || {
                        let offers = of.offers().await;
                        let offer = offers.iter().find(|offer| offer.launch == launch);
                        let lease = offer.and_then(|offer| offer.newest()).expect("its lease");
                        !lease.takes.is_empty() && !lease.declines.is_empty()
                    },
                )
                .await;
                // One more look changes nothing.
                let again = of.looks().await;
                assert!(
                    again.taken.is_empty() && again.declined.is_empty(),
                    "{again:?}"
                );
                let offers = of.offers().await;
                let offer = offers.iter().find(|offer| offer.launch == launch);
                let lease = offer.and_then(|offer| offer.newest()).expect("its lease");
                let hosts: Vec<_> = lease
                    .takes
                    .iter()
                    .map(|take| take.host.as_deref())
                    .collect();
                assert_eq!(hosts, [Some(takes.id)], "{kind} is taken once");
                let [decline] = &lease.declines[..] else {
                    panic!("one decline of {kind}: {:?}", lease.declines);
                };
                assert_eq!((&*decline.host, &*decline.reason), (declines.id, "kind"));
                assert!(decline.words.starts_with(words), "{}", decline.words);
            }

            // It stands at the one that took it, and the other made nothing
            // of it and asked its merge queue nothing, by which alone the
            // repository's own code runs for a place.
            assert!(!takes.has_of(name).is_empty(), "{kind} at {}", takes.id);
            assert_eq!(declines.has_of(name), Vec::<String>::new(), "{kind}");
            assert_eq!(declines.asked(), asked, "{kind}");
        }
        assert_eq!(deploys.asked(), "", "no place of the deploys is equipped");
        let equipped = agents.asked().matches("equip main --at").count();
        assert_eq!(equipped, 2, "the chore and the talk: {}", agents.asked());
        let _ = tasks.stop(WAITS).await;
    });
}

/// The system's clock, which the leases of the test run by.
fn now() -> Seconds {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs()
}

/// host-attachment's "The name that flume uses" and place-status's "The
/// name at flume host's start": what a user reads before it attaches, and
/// after.
#[test]
fn the_name_that_an_attach_kept_is_the_computers() {
    let host = Host::of_flume("kept-name");
    host.configure("[host]\nkinds = { only = [\"timber/publish\", \"timber/apply\"] }\n");
    let takes = "this computer's settings take only timber/publish and timber/apply";
    let status = |json: bool| {
        let words: &[&str] = if json {
            &["status", "--json"]
        } else {
            &["status"]
        };
        let ran = host.flume(&host.scratch.root, words, &[]);
        assert_eq!(ran.code, 0, "{}", ran.text);
        ran.text
    };
    let computer = || {
        let read: Value = serde_json::from_str(&status(true)).expect("status's answer");
        read["status"]["host"]["computer"].clone()
    };
    let system = computer();
    assert_eq!(system["kept"], false, "{system}");
    let name = system["name"]
        .as_str()
        .expect("the system's name")
        .to_string();
    let said = status(false);
    assert!(
        said.contains(&format!("this computer's name is {name}")) && said.contains(takes),
        "{said}"
    );
    let started = host.flume_host.take().expect("flume host").stop();
    for line in [&format!("this computer's name is {name}") as &str, takes] {
        assert_eq!(started.matches(line).count(), 1, "{line} in {started}");
    }

    let file = host.scratch.path("config/flume/accounts/acct-1/host.toml");
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the account's folder");
    let attached = format!("format = \"weir-attachment/1\"\nhost_id = \"{AGENTS}\"\naccount_id = \"acct-1\"\ncloud_origin = \"http://127.0.0.1:9\"\ndrives = []\n");
    std::fs::write(&file, &attached).expect("host.toml");
    assert_eq!(
        computer(),
        system,
        "a file of an earlier flume keeps no name"
    );
    host.flume_host.take().expect("flume host").stop();

    std::fs::write(
        &file,
        format!("{attached}\nhost_name = \"studio-agents\"\n"),
    )
    .expect("host.toml");
    assert_eq!(computer(), json!({"name": "studio-agents", "kept": true}));
    let said = status(false);
    assert!(
        said.contains("this computer's name is studio-agents"),
        "{said}"
    );
}
