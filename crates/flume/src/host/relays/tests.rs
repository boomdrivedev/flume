//! The relays of one connection, over the fakes: each check's refusal in
//! the form's words, a whole relay with a page that holds the browser's
//! half of the keys, its ends, the bound on how many run at once, and that
//! nothing it carried is said or kept. The member's check is the test's own;
//! the host's signature is weir's, by the key made up for the worked
//! example.

use super::member::{message, Copy, NAMESPACE};
use super::seal::tests::{hex, offer, text, vector};
use super::seal::{Opening, Sealing};
use super::*;
use ed25519_dalek::VerifyingKey;
use flume_conformance::engine::world::{
    launch, launched, patch_that_hibernates, World, REPOSITORY,
};
use flume_core::KEEP_OPEN;
use flume_fakes::FakeAgent;
use flume_seams::{
    AgentState, Carry, EndHeld, EndOf, Host as _, Identity, Launch, PromptBy, StageState, StopKind,
};
use futures::future::BoxFuture;
use serde_json::{json, Value};
use std::future::Future;
use std::os::unix::process::ExitStatusExt as _;
use std::pin::Pin;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, Ordering};
use weir_attach::{write_attachment, Attachment, HeadWords, Keychain, Runs, StoreEnd, StoreRun};
use weir_resident::kit::{cloud, Cloud};
use weir_resident::store::Folders;
use weir_sign::soft::{Made, SoftKey};

const ORIGIN: &str = "https://boomdrive.example";
const DRIVE: &str = "atlas";
const NOW: i64 = 1_798_488_000;

/// macOS's keychain as weir reads it, its program a stand-in that runs
/// nothing: it prints the key made up for the worked example, or, while it
/// is locked, ends as `security` does then.
#[derive(Default)]
struct Keychained {
    locked: AtomicBool,
}

impl Keychained {
    /// The exit code of `security` on a keychain that is locked and may not
    /// ask its person.
    const LOCKED: i32 = 36;

    fn lock(&self, locked: bool) {
        self.locked.store(locked, Ordering::SeqCst);
    }
}

impl Runs for Keychained {
    fn run<'a>(
        &'a self,
        _: StoreRun,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = std::io::Result<StoreEnd>> + Send + 'a>> {
        let (code, output) = if self.locked.load(Ordering::SeqCst) {
            (Keychained::LOCKED, String::new())
        } else {
            let key: [u8; 32] = seal::read(text(&vector(), "/private/host")).expect("the key");
            (0, key.iter().map(|byte| format!("{byte:02x}")).collect())
        };
        Box::pin(std::future::ready(Ok(StoreEnd {
            status: Some(ExitStatus::from_raw(code << 8)),
            stopped: None,
            output: output.into_bytes().into(),
            cut: false,
        })))
    }
}

/// The id of the relay `at`, in the form the cloud makes one.
fn relay(at: usize) -> String {
    format!("0000000{at}-0000-4000-8000-000000000000")
}

/// Answers each check of a member as a test says.
struct Says(Mutex<Result<(), Unstanding>>);

impl Members for Says {
    fn stand<'a>(&'a self, _: &'a Attached, _: &'a Asked) -> BoxFuture<'a, Result<(), Unstanding>> {
        let says = self.0.lock().unwrap().clone();
        Box::pin(async move { says })
    }
}

/// The member of the ledgers' asks.
const MEMBER: &str = "mbr-00000000-0000-4000-9000-000000000001";

/// The member's passkey.
fn passkey() -> SoftKey {
    SoftKey::new(Made::Passkey, 1)
}

/// `key`'s OpenSSH line.
fn key_line(key: &SoftKey) -> String {
    key.public_key().to_openssh().expect("the key's line")
}

/// An account's ledger at a cloud on this computer, and the computer's own
/// copy of it, which checks each member.
struct Account {
    cloud: Cloud,
    copy: Copy,
    tasks: Tasks,
    _folder: tempfile::TempDir,
}

impl Account {
    /// The account whose ledger holds what `written` writes.
    async fn new(written: impl FnOnce(&Cloud)) -> Account {
        let cloud = Cloud::serve().await;
        written(&cloud);
        let folder = tempfile::tempdir().expect("a folder");
        let folders = Folders {
            data: folder.path().join("data"),
            state: folder.path().join("state"),
        };
        let build = weir_resident::store::Build::new("a1", "b1");
        let mut opening = weir_ledger::opening(&folders, "acct-1", build);
        opening.attached = Some(cloud.attached(folder.path(), "acct-1"));
        let words = weir_ledger::Words::new(
            HeadWords::new(cloud::DOMAIN, "example").expect("the heads' words"),
            crate::host::attach::labels().expect("the calls' labels"),
        );
        let tasks = Tasks::new();
        let copy = Copy::open(opening, words, &tasks).await.expect("the copy");
        Account {
            cloud,
            copy,
            tasks,
            _folder: folder,
        }
    }

    /// The ask of `page` as [`MEMBER`], touched by `key` in this ledger.
    fn touched(&self, page: &mut Page, key: &SoftKey) {
        page.asked.member = MEMBER.into();
        let message = message(&domain(&self.cloud), &page.asked);
        page.asked.touch = key.sign(NAMESPACE, message.as_bytes());
    }

    /// Shuts the copy, and ends the account.
    async fn end(&self) {
        let within = Duration::from_secs(10);
        self.tasks.stop(within).await.expect("the copy is shut");
    }
}

impl Members for Account {
    fn stand<'a>(
        &'a self,
        _: &'a Attached,
        asked: &'a Asked,
    ) -> BoxFuture<'a, Result<(), Unstanding>> {
        Box::pin(self.copy.stand(asked))
    }
}

/// The domain of the ledger that `cloud` holds: the digest of its first
/// entry, which is the root of the tree over that entry alone.
fn domain(cloud: &Cloud) -> String {
    let root = cloud.root_at(1).0;
    let digits: String = root.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{digits}")
}

/// The time `hh:mm` on the day of the ledgers' entries.
fn at(hhmm: &str) -> String {
    format!("2026-12-14T{hhmm}:00Z")
}

/// Writes a ledger of the one form, as the cloud and its owner write one:
/// the owner's first key and role, a machine's key that they signed at the
/// head of the first entry, and a team that they made.
fn one_form(cloud: &Cloud) {
    let (owner, machine) = (passkey(), key_line(&SoftKey::new(Made::Plain, 2)));
    let signed = |namespace: &str, lines: &[&str]| {
        let message: String = lines.iter().map(|line| format!("{line}\n")).collect();
        owner.sign(namespace, message.as_bytes())
    };
    cloud.write(
        "v1.FirstKeyRegistered",
        json!({
            "member": MEMBER,
            "credential": "credential-1",
            "key": key_line(&owner),
            "vouchedBy": { "is": "sign_in", "signedIn": at("08:55") },
            "at": at("09:00"),
        }),
    );
    let domain = domain(cloud);
    cloud.write(
        "v1.RoleGranted",
        json!({
            "member": MEMBER,
            "role": "owner",
            "givenBy": { "is": "membership", "signedIn": at("08:55") },
            "at": at("09:00"),
        }),
    );
    let registered = [
        "timber-key/1",
        "machine-registered",
        &domain,
        "deneb",
        &machine,
        "",
        "",
        "1",
        &domain,
        MEMBER,
    ];
    cloud.write(
        "v1.MachineKeyRegistered",
        json!({
            "machine": "deneb",
            "key": machine,
            "size": 1,
            "head": domain,
            "by": MEMBER,
            "signature": signed("timber-key", &registered),
            "at": at("09:10"),
        }),
    );
    let team = "team-00000000-0000-4000-8000-000000000001";
    let made = [
        "timber-grant/1",
        "team-made",
        &domain,
        team,
        "release",
        "",
        MEMBER,
    ];
    cloud.write(
        "v1.TeamMade",
        json!({
            "team": team,
            "name": "release",
            "description": "",
            "by": MEMBER,
            "signature": signed("timber-grant", &made),
            "at": at("09:20"),
        }),
    );
}

/// Revokes the member's passkey in the ledger that [`one_form`] wrote, as
/// they do with that key. Its registration, the first entry, is their last
/// key event before.
fn revoked(cloud: &Cloud) {
    let (key, domain) = (key_line(&passkey()), domain(cloud));
    let lines = [
        "timber-key/1",
        "revoked",
        &domain,
        MEMBER,
        &key,
        &domain,
        MEMBER,
    ];
    let message: String = lines.iter().map(|line| format!("{line}\n")).collect();
    cloud.write(
        "v1.MemberKeyRevoked",
        json!({
            "member": MEMBER,
            "key": key,
            "by": MEMBER,
            "previous": domain,
            "signature": passkey().sign("timber-key", message.as_bytes()),
            "at": at("11:00"),
        }),
    );
}

/// Writes the same member's first key in the ledger's form before, whose
/// sign-in stood beside the key and not in what vouches for it.
fn form_before(cloud: &Cloud) {
    cloud.write(
        "v1.FirstKeyRegistered",
        json!({
            "member": MEMBER,
            "credential": "credential-1",
            "key": key_line(&passkey()),
            "signedIn": at("08:55"),
            "at": at("09:00"),
        }),
    );
}

/// A computer attached to the drive `atlas`, its places over the fakes.
struct Computer {
    world: Arc<World>,
    members: Arc<Says>,
    keychain: Arc<Keychained>,
    relays: Relays,
    attached: Attached,
    tasks: Tasks,
    said: Arc<Mutex<Vec<String>>>,
    _folder: tempfile::TempDir,
}

/// The browser's side of one relay.
struct Page {
    key: Option<RelayKey>,
    asked: Asked,
}

/// The browser's two ways of a relay once it is offered.
struct Open {
    relay: String,
    keys: Sealing,
    screens: Opening,
}

impl Computer {
    fn new() -> Computer {
        let world = World::new();
        world.host.set_attached_drives(&[DRIVE]);
        world.drives.open(DRIVE);
        let world = Arc::new(world);
        let folder = tempfile::tempdir().expect("a folder");
        let host_toml = folder.path().join("acct-1").join("host.toml");
        std::fs::create_dir_all(host_toml.parent().unwrap()).expect("the account's folder");
        write_attachment(
            &host_toml,
            &Attachment {
                host_id: text(&vector(), "/host").into(),
                account_id: "acct-1".into(),
                cloud_origin: Origin::read(ORIGIN).expect("an origin"),
                drives: vec![weir_attach::Drive {
                    id: DRIVE.into(),
                    name: None,
                    stores: vec![],
                }],
                tools: toml::Table::new(),
            },
        )
        .expect("host.toml");
        let cores: Build = {
            let world = world.clone();
            Arc::new(move || Ok(world.engine()))
        };
        let members = Arc::new(Says(Mutex::new(Ok(()))));
        let relays = Relays::new(cores, members.clone()).with_now(Arc::new(|| NOW));
        let keychain = Arc::new(Keychained::default());
        Computer {
            world,
            members,
            keychain: keychain.clone(),
            relays,
            attached: Attached {
                account: "acct-1".into(),
                host_toml,
                keys: Arc::new(Keychain::default_keychain().keys(keychain)),
                labels: crate::host::attach::labels().expect("the calls' labels"),
                written: Default::default(),
                stirs: Arc::default(),
            },
            tasks: Tasks::new(),
            said: Arc::default(),
            _folder: folder,
        }
    }

    /// The computer, which checks each member by `account`'s ledger.
    fn checking_by(mut self, account: &Arc<Account>) -> Computer {
        self.relays.members = account.clone();
        self
    }

    /// A desk of one connection of the computer.
    fn desk(&self) -> Desk {
        let said = self.said.clone();
        let say: Say = Arc::new(move |line| said.lock().unwrap().push(line.to_string()));
        Desk::new(
            &self.relays,
            &self.attached,
            &self.tasks,
            &say,
            &Clock::system(),
        )
    }

    /// A fix of `atlas` named `name` whose code agent is live; its place's
    /// id in the store, and its agent.
    fn fix(&self, name: &str) -> (String, Identity) {
        launched(&self.world.engine.launch(&Launch {
            drive: Some(DRIVE.into()),
            ..launch("fix", name, Some("x"))
        }))
        .expect("launched");
        let id = World::id("fix", name);
        self.world.settle(&id);
        (self.store_id(&id), World::identity("fix", name, "code", 1))
    }

    fn store_id(&self, id: &PlaceId) -> String {
        let held = self.world.held(id).expect("the place's held state");
        flume_core::drive::store_id(held.trace.as_ref()).expect("its trace")
    }
}

impl Page {
    /// A page that asks for `place` under the relay id `relay`.
    fn new(relay: &str, place: &str) -> Page {
        let key = RelayKey::make().unwrap();
        Page {
            asked: Asked {
                relay: relay.into(),
                drive: DRIVE.into(),
                place: place.into(),
                member: "member-1".into(),
                key: seal::written(&key.public()),
                nonce: seal::written(&[3; 16]),
                touched_at: written_time(NOW - 60),
                touch: "a touch".into(),
                wake: false,
            },
            key: Some(key),
        }
    }

    /// The relay opened by the `v10.RelayOffered` `offered`, its signature
    /// checked by the host's key as a browser checks it.
    fn open(&mut self, offered: &Value) -> Open {
        let host = seal::read(text(&vector(), "/hostKey")).expect("the host's key");
        let offer = Offer {
            origin: Origin::read(ORIGIN).expect("an origin"),
            relay: self.asked.relay.clone(),
            drive: self.asked.drive.clone(),
            place: self.asked.place.clone(),
            member: self.asked.member.clone(),
            key: seal::read(&self.asked.key).unwrap(),
            nonce: seal::read(&self.asked.nonce).unwrap(),
            computers: seal::read(offered["key"].as_str().unwrap()).unwrap(),
            ends_at: offered["ends_at"].as_str().unwrap().into(),
        };
        assert_eq!(offer.ends_at, written_time(NOW - 60 + GOOD_FOR));
        let context = offer.context(&host);
        let signature: [u8; 64] = seal::read(offered["signature"].as_str().unwrap()).unwrap();
        VerifyingKey::from_bytes(&host)
            .unwrap()
            .verify_strict(&context, &ed25519_dalek::Signature::from_bytes(&signature))
            .expect("the offer is signed by the host");
        let key = self.key.take().expect("offered once");
        let (screens, keys) = key.agree(&offer.computers, &context).unwrap();
        Open {
            relay: offer.relay,
            keys: keys.turned(),
            screens: screens.turned(),
        }
    }
}

impl Open {
    fn say(&mut self, desk: &mut Desk, line: Value) {
        let (number, sealed) = self.keys.seal(line.to_string().as_bytes()).unwrap();
        desk.keys(&self.relay, number as i64, sealed);
    }

    /// The next line of the computer's, each screen said seen as it comes.
    async fn line(&mut self, desk: &mut Desk) -> Value {
        let (name, args) = frame(desk).await;
        assert_eq!(name, "v10.RelayScreen", "{args}");
        let number = args["number"].as_i64().unwrap();
        let opened = self
            .screens
            .open(number, args["sealed"].as_str().unwrap())
            .expect("the line opens");
        let line: Value = serde_json::from_slice(&opened).unwrap();
        if line.get("screen").is_some() {
            self.say(desk, json!({ "seen": number }));
        }
        line
    }
}

/// The next frame of `desk`, held to its schema: its name and its args.
async fn frame(desk: &mut Desk) -> (String, Value) {
    let frame: Value = serde_json::from_str(&desk.next().await).expect("a frame");
    let name = frame["name"].as_str().expect("a name").to_string();
    flume_host_socket::check(&name, &frame["args"]).unwrap_or_else(|refused| panic!("{refused}"));
    (name, frame["args"].clone())
}

/// The reason `asked` is refused for.
async fn refusal(computer: &Computer, asked: Asked) -> String {
    let mut desk = computer.desk();
    desk.asked(asked);
    let (name, args) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayRefused", "{args}");
    args["reason"].as_str().unwrap().to_string()
}

/// A page gets the agent's screen, sealed, and types to the agent as if at
/// its keyboard; and nothing of what went by is said or stands in a store.
#[tokio::test]
async fn a_page_gets_the_agents_screen_and_types_to_it() {
    let computer = Computer::new();
    let (place, agent) = computer.fix("one");
    let terminal = &computer.world.terminal;
    terminal.set_screen(&agent, Some("relayed-screen"));
    terminal.log.clear();
    let mut page = Page::new(&relay(1), &place);
    let mut desk = computer.desk();
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    let mut open = page.open(&offered);
    assert_eq!(open.line(&mut desk).await["screen"], "relayed-screen");

    open.say(&mut desk, json!({ "text": "relayed-typed" }));
    let shown = open.line(&mut desk).await;
    assert_eq!(shown["screen"], "relayed-screen\nrelayed-typed");
    open.say(&mut desk, json!({ "keys": ["enter"] }));
    assert_eq!(open.line(&mut desk).await["screen"], "relayed-screen");
    assert_eq!(
        terminal.sent_to(&agent).last().map(String::as_str),
        Some("relayed-typed")
    );
    assert!(terminal.log.of("send").is_empty(), "the relay is no send");

    terminal.kill(&agent);
    let (name, ended) = frame(&mut desk).await;
    assert_eq!(
        (name.as_str(), &ended["reason"]),
        ("v10.RelayEnded", &json!("gone"))
    );
    let said = computer.said.lock().unwrap().clone();
    assert!(said.is_empty(), "{said:?}");
    let held = computer.world.held(&World::id("fix", "one")).unwrap();
    let held = serde_json::to_string(&held).unwrap();
    // The start's own secret stands there, so what went by has a mark of its own.
    assert!(!held.contains("relayed-"), "{held}");
}

/// Who may open the agent's terminal reads what a start was given on the
/// relay, its secrets hidden, and it is no input of theirs. A member whom the
/// computer does not let open it gets no offer, and a line of theirs gets no
/// answer.
#[tokio::test]
async fn a_start_is_given_to_who_may_open_the_terminal() {
    let computer = Computer::new();
    let (place, agent) = computer.fix("one");
    let ask = || json!({ "given": { "stage": "code", "start": 1 } });
    let mut desk = computer.desk();

    *computer.members.0.lock().unwrap() = Err(Unstanding::Touch);
    desk.asked(Page::new(&relay(1), &place).asked);
    let (name, args) = frame(&mut desk).await;
    assert_eq!(
        (name.as_str(), &args["reason"]),
        ("v10.RelayRefused", &json!("touch"))
    );
    desk.keys(&relay(1), 0, seal::written(ask().to_string().as_bytes()));
    let more = tokio::time::timeout(Duration::from_millis(200), desk.next()).await;
    assert!(more.is_err(), "it was answered {more:?}");

    *computer.members.0.lock().unwrap() = Ok(());
    let typed = computer.world.terminal.sent_to(&agent);
    let mut page = Page::new(&relay(2), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    open.line(&mut desk).await;
    open.say(&mut desk, ask());
    let line = open.line(&mut desk).await;
    let prompt = computer.world.prompt(&World::id("fix", "one"), &agent);
    assert!(prompt.is_some(), "the agent was sent no prompt");
    let text = line["given"]["sessions"][0]["text"].as_str();
    assert_eq!(text, prompt.as_deref(), "{line}");
    open.say(
        &mut desk,
        json!({ "given": { "stage": "code", "start": 7 } }),
    );
    let line = open.line(&mut desk).await;
    assert!(
        line["given"]["refused"]
            .as_str()
            .is_some_and(|why| why.contains("its last is 1")),
        "{line}"
    );
    assert_eq!(computer.world.terminal.sent_to(&agent), typed);
}

/// What the page that the cloud served before `given` and `size` takes a line
/// of the computer's for, as its own `toldLineOf` reads one; none where it
/// leaves the relay.
fn older_page_reads(line: &Value) -> Option<&'static str> {
    let line = line.as_object()?;
    if line.get("screen").is_some_and(Value::is_string) {
        return Some("screen");
    }
    ["unread", "untyped"]
        .into_iter()
        .find(|kind| line.contains_key(*kind))
}

/// A page that knows neither ask gets no line that it leaves the relay at,
/// with an agent that lives and once it has ended; and the line that it would
/// leave at goes to a page that asked, alone.
#[tokio::test]
async fn an_older_page_gets_no_line_that_it_does_not_know() {
    let computer = Computer::new();
    let (place, agent) = computer.fix("one");
    let mut desk = computer.desk();
    let mut page = Page::new(&relay(1), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    let read =
        |line: &Value| older_page_reads(line).unwrap_or_else(|| panic!("it leaves at {line}"));
    let first = open.line(&mut desk).await;
    assert!(first["takes"].is_array(), "{first}");
    assert_eq!(read(&first), "screen");
    open.say(&mut desk, json!({ "keys": ["hyper+x"] }));
    assert_eq!(read(&open.line(&mut desk).await), "untyped");
    open.say(&mut desk, json!({ "text": "yes" }));
    assert_eq!(read(&open.line(&mut desk).await), "screen");
    open.say(
        &mut desk,
        json!({ "given": { "stage": "code", "start": 1 } }),
    );
    let line = open.line(&mut desk).await;
    assert!(line.get("given").is_some(), "{line}");
    assert_eq!(older_page_reads(&line), None);
    desk.left(&relay(1));

    computer
        .world
        .terminal
        .set_state(&agent, AgentState::Stopped);
    computer.world.settle(&World::id("fix", "one"));
    let mut page = Page::new(&relay(2), &place);
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    let mut open = page.open(&offered);
    assert_eq!(read(&open.line(&mut desk).await), "unread");
    open.say(&mut desk, json!({ "text": "yes" }));
    assert_eq!(read(&open.line(&mut desk).await), "untyped");
}

/// What a page that knows both asks sends on a relay whose first line is
/// `first`: each that the computer said there that it takes, and no other.
fn page_asks(first: &Value) -> Vec<Value> {
    let asks = [
        ("given", json!({ "given": { "stage": "code", "start": 1 } })),
        ("size", json!({ "size": { "columns": 120, "rows": 40 } })),
    ];
    let takes = first["takes"].as_array().cloned().unwrap_or_default();
    asks.into_iter()
        .filter(|(name, _)| takes.contains(&json!(name)))
        .map(|(_, ask)| ask)
        .collect()
}

/// A page asks an older computer neither, whose first line says nothing of
/// what it takes; and this one both, each of which it answers as itself.
#[tokio::test]
async fn a_page_asks_only_a_computer_that_said_it_knows_the_ask() {
    for first in [
        flume_core::RelayLine::Screen("> ".into()),
        flume_core::RelayLine::Unread("slow".into()),
    ] {
        let older = serde_json::to_value(first).unwrap();
        assert!(page_asks(&older).is_empty(), "{older}");
    }

    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let mut desk = computer.desk();
    let mut page = Page::new(&relay(1), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    let first = open.line(&mut desk).await;
    let asks = page_asks(&first);
    assert_eq!(asks.len(), 2, "{first}");
    for (ask, answer) in asks.into_iter().zip(["given", "screen"]) {
        open.say(&mut desk, ask);
        let line = open.line(&mut desk).await;
        assert!(line.get(answer).is_some(), "{line}");
    }
}

/// A computer that meets a line of a page that it does not know, as an older
/// one meets `given` and `size`, answers that it was not typed, and the relay
/// goes on.
#[tokio::test]
async fn a_line_that_the_computer_does_not_know_ends_no_relay() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let mut desk = computer.desk();
    let mut page = Page::new(&relay(1), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    open.line(&mut desk).await;
    open.say(&mut desk, json!({ "later": { "stage": "code" } }));
    let line = open.line(&mut desk).await;
    assert!(line["untyped"].is_string(), "{line}");
    open.say(&mut desk, json!({ "text": "yes" }));
    let line = open.line(&mut desk).await;
    assert!(
        line["screen"]
            .as_str()
            .is_some_and(|screen| screen.contains("yes")),
        "{line}"
    );
}

/// What a start was given is read once no agent of its place runs: with no
/// terminal asked, and by the same check of the member.
#[tokio::test]
async fn an_ended_places_start_is_given_with_no_terminal() {
    let computer = Computer::new();
    let (place, agent) = computer.fix("one");
    let id = World::id("fix", "one");
    let prompt = computer.world.prompt(&id, &agent);
    assert!(prompt.is_some(), "the agent was sent no prompt");
    computer
        .world
        .terminal
        .set_state(&agent, AgentState::Stopped);
    computer.world.settle(&id);
    let asked = |calls: Vec<String>| {
        let relays = calls.into_iter().filter(|call| call.starts_with("relay"));
        relays.count()
    };
    let before = asked(computer.world.terminal.log.calls());

    *computer.members.0.lock().unwrap() = Err(Unstanding::Touch);
    let page = Page::new(&relay(1), &place);
    assert_eq!(refusal(&computer, page.asked).await, "touch");
    *computer.members.0.lock().unwrap() = Ok(());

    let mut desk = computer.desk();
    let mut page = Page::new(&relay(2), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    let line = open.line(&mut desk).await;
    assert_eq!(line["ended"], true, "{line}");
    assert!(line["unread"].is_string(), "{line}");
    open.say(
        &mut desk,
        json!({ "given": { "stage": "code", "start": 1 } }),
    );
    let line = open.line(&mut desk).await;
    assert_eq!(
        line["given"]["sessions"][0]["text"].as_str(),
        prompt.as_deref(),
        "{line}"
    );
    assert_eq!(asked(computer.world.terminal.log.calls()), before);
}

/// A page asks for a size, and its next screen says the size that the
/// computer gave; one out of the bounds is no size, and asks for nothing.
#[tokio::test]
async fn a_page_asks_for_a_size_and_its_next_screen_says_the_one_that_holds() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let mut desk = computer.desk();
    let mut page = Page::new(&relay(1), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    open.line(&mut desk).await;
    open.say(&mut desk, json!({ "size": { "columns": 2, "rows": 1 } }));
    let line = open.line(&mut desk).await;
    assert!(
        line["untyped"]
            .as_str()
            .is_some_and(|why| why.contains("from 20 to 500 columns")),
        "{line}"
    );
    open.say(&mut desk, json!({ "size": { "columns": 120, "rows": 40 } }));
    let line = open.line(&mut desk).await;
    assert_eq!(
        (&line["columns"], &line["rows"]),
        (&json!(120), &json!(40)),
        "{line}"
    );
}

/// Each check that refuses an ask is named in the form's words.
#[tokio::test]
async fn a_refusal_says_which_check_refused() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let asked = Page::new(&relay(1), &place).asked;
    let with = |change: fn(&mut Asked)| {
        let mut asked = asked.clone();
        change(&mut asked);
        asked
    };
    for (reason, asked) in [
        (
            "touch",
            with(|asked| asked.touched_at = written_time(NOW - GOOD_FOR)),
        ),
        (
            "touch",
            with(|asked| asked.touched_at = written_time(NOW + AHEAD + 1)),
        ),
        ("place", with(|asked| asked.drive = "other".into())),
        ("place", with(|asked| asked.place = "0".repeat(32))),
    ] {
        assert_eq!(refusal(&computer, asked).await, reason);
    }

    computer.world.terminal.refuse_relay(Some("no relay here"));
    assert_eq!(refusal(&computer, asked.clone()).await, "terminal");
    computer.world.terminal.refuse_relay(None);

    *computer.members.0.lock().unwrap() = Err(Unstanding::Touch);
    assert_eq!(refusal(&computer, asked.clone()).await, "touch");
    // The member is checked before any word of the place.
    let unknown = with(|asked| asked.place = "0".repeat(32));
    assert_eq!(refusal(&computer, unknown).await, "touch");
    *computer.members.0.lock().unwrap() = Err(Unstanding::Ledger("no head".into()));
    assert_eq!(refusal(&computer, asked.clone()).await, "ledger");
    let said = computer.said.lock().unwrap().clone();
    assert!(
        matches!(said.as_slice(), [line] if line.contains("acct-1") && line.contains("no head")),
        "{said:?}"
    );
}

/// A member whose key stands in the account's ledger, among a machine's key
/// and a team, is offered the terminal, by the computer's own read of that
/// ledger; a touch by any other key is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_member_of_the_ledger_is_let_in() {
    let account = Arc::new(Account::new(one_form).await);
    let computer = Computer::new().checking_by(&account);
    let (place, _) = computer.fix("one");
    let mut other = Page::new(&relay(1), &place);
    account.touched(&mut other, &SoftKey::new(Made::Passkey, 3));
    assert_eq!(refusal(&computer, other.asked).await, "touch");

    let mut page = Page::new(&relay(2), &place);
    account.touched(&mut page, &passkey());
    let mut desk = computer.desk();
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    let said = computer.said.lock().unwrap().clone();
    assert_eq!(name, "v10.RelayOffered", "{offered} {said:?}");
    assert!(said.is_empty(), "{said:?}");
    page.open(&offered).line(&mut desk).await;
    drop(desk);
    account.end().await;
}

/// A ledger of the form before is not read, so no key of it stands: the ask
/// is refused as `ledger`, and the line said names the entry.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ledger_of_the_form_before_is_refused() {
    let account = Arc::new(Account::new(form_before).await);
    let computer = Computer::new().checking_by(&account);
    let (place, _) = computer.fix("one");
    let mut page = Page::new(&relay(1), &place);
    account.touched(&mut page, &passkey());
    assert_eq!(refusal(&computer, page.asked).await, "ledger");
    let said = computer.said.lock().unwrap().clone();
    assert!(
        matches!(said.as_slice(), [line] if line.contains("acct-1")
            && line.contains("entry `1`, `v1.FirstKeyRegistered`")),
        "{said:?}"
    );
    account.end().await;
}

/// A member's message is worth what the computer's own copy of the ledger
/// says of its key: it holds by the member's passkey, not by another key,
/// and no more once an entry revoked the passkey. Where the ledger is not
/// read, nothing is said of it but why.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_members_message_is_checked_by_the_ledger() {
    use crate::host::member_messages::{checked, tests as messages};
    use flume_core::Signature;
    let says = |keys, key: &SoftKey| {
        let mut sent = messages::example();
        sent.by = MEMBER.into();
        let sent = messages::sent_by(key, sent);
        let mut found = checked(messages::DRIVE, &keys, std::slice::from_ref(&sent));
        found.remove(&sent.id).expect("an answer to the message")
    };
    let of = || std::collections::BTreeSet::from([MEMBER.to_string()]);

    let account = Account::new(one_form).await;
    let read = says(account.copy.standing(of()).await, &passkey());
    assert!(matches!(read, Signature::Holds), "{read:?}");
    let other = SoftKey::new(Made::Passkey, 3);
    let read = says(account.copy.standing(of()).await, &other);
    assert!(matches!(read, Signature::Fails(_)), "another key: {read:?}");

    revoked(&account.cloud);
    let read = says(account.copy.standing(of()).await, &passkey());
    assert!(matches!(read, Signature::Fails(_)), "revoked: {read:?}");
    account.end().await;

    let account = Account::new(form_before).await;
    let read = says(account.copy.standing(of()).await, &passkey());
    assert!(
        matches!(&read, Signature::Unread(why) if why.contains("v1.FirstKeyRegistered")),
        "{read:?}"
    );
    account.end().await;
}

/// weir signs an offer over the bytes that flume salts the relay's keys
/// with: those of the worked example, by the example's made-up key.
#[tokio::test]
async fn weir_signs_the_bytes_that_flume_salts_a_relay_with() {
    let vector = vector();
    let signed = signed(&Computer::new().attached, &offer(&vector))
        .await
        .expect("signed");
    assert_eq!(signed.context, hex(text(&vector, "/offerContext")));
    assert_eq!(
        seal::written(&signed.signature),
        text(&vector, "/offered/signature")
    );
}

/// A locked key store refuses each ask as `terminal`, said once by the
/// store's own words, and the ask after it opens is offered on the same
/// connection.
#[tokio::test]
async fn a_locked_key_store_refuses_an_ask_until_it_opens() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let mut desk = computer.desk();
    computer.keychain.lock(true);
    for at in 1..=2 {
        desk.asked(Page::new(&relay(at), &place).asked);
        let (name, args) = frame(&mut desk).await;
        assert_eq!(name, "v10.RelayRefused", "{args}");
        assert_eq!(args["reason"], "terminal");
    }
    let said = computer.said.lock().unwrap().clone();
    assert!(
        matches!(said.as_slice(), [line] if line.contains("acct-1")
            && line.contains("security find-generic-password")
            && line.contains("36")),
        "{said:?}"
    );

    computer.keychain.lock(false);
    let mut page = Page::new(&relay(3), &place);
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    page.open(&offered).line(&mut desk).await;
}

/// A sleeping agent is woken only where the ask says so, with none of the
/// member's words, and then relayed.
#[tokio::test]
async fn a_sleeping_agent_is_woken_where_the_ask_says_so() {
    let computer = Computer::new();
    let id = computer
        .world
        .researching(Launch {
            drive: Some(DRIVE.into()),
            ..launch("research", "one", Some("weigh the options"))
        })
        .expect("a talk at work");
    let slept = computer.world.engine().hibernate(&id, false);
    assert_eq!(slept.refusal(), None);
    let mut page = Page::new(&relay(1), &computer.store_id(&id));
    assert_eq!(refusal(&computer, page.asked.clone()).await, "asleep");

    // A key store that signs no offer wakes no agent for it.
    page.asked.wake = true;
    computer.keychain.lock(true);
    assert_eq!(refusal(&computer, page.asked.clone()).await, "terminal");
    computer.keychain.lock(false);
    page.asked.wake = false;
    assert_eq!(refusal(&computer, page.asked.clone()).await, "asleep");

    page.asked.wake = true;
    let mut desk = computer.desk();
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    let mut open = page.open(&offered);
    assert!(open.line(&mut desk).await["screen"].is_string());
}

/// An agent that sleeps on its open question is woken the same way, in its
/// own session: the question stays open under its key, and what the member
/// types answers it once the agent records it.
#[tokio::test]
async fn an_agent_asleep_on_its_question_is_woken_with_it_open() {
    let computer = Computer::new();
    let world = &computer.world;
    let (id, asleep) = (
        World::id("patch", "one"),
        World::identity("patch", "one", "code", 1),
    );
    world.agent.set_session(&asleep, "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world
        .kinds
        .set_kinds(REPOSITORY, vec![patch_that_hibernates()]);
    launched(&world.engine.launch(&Launch {
        drive: Some(DRIVE.into()),
        ..launch("patch", "one", Some("mend it"))
    }))
    .expect("launched");
    world.settle(&id);
    let code = || world.held(&id).expect("held").stages[0].clone();
    let secret = || code().start.expect("a start").secret.0;
    let asked = world.engine().needs(
        &asleep.to_string(),
        &secret(),
        "Which file?",
        StopKind::NeedsAnswer,
    );
    assert_eq!(asked.refusal(), None);
    world.settle(&id);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let question = |world: &World| {
        let held = world.held(&id).expect("held");
        let of_code = |end: &&EndHeld| matches!(end.of, EndOf::Stage { .. });
        let ends: Vec<_> = held.ends.iter().filter(of_code).collect();
        let [end] = ends.as_slice() else {
            panic!("the stage's ends: {ends:?}")
        };
        (end.of.end_key().to_string(), end.answer.clone())
    };
    let (key, answer) = question(world);
    assert_eq!(answer, None);
    let mut page = Page::new(&relay(1), &computer.store_id(&id));
    assert_eq!(refusal(&computer, page.asked.clone()).await, "asleep");

    page.asked.wake = true;
    let mut desk = computer.desk();
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    let mut open = page.open(&offered);
    assert!(open.line(&mut desk).await["screen"].is_string());
    world.settle(&id);
    assert_eq!(question(world), (key.clone(), None), "the question woken");
    assert_eq!(code().state, StageState::EndedShort);

    let woken = Identity {
        resume: 1,
        ..asleep
    };
    open.say(&mut desk, json!({ "text": "notes.md" }));
    let shown = open.line(&mut desk).await;
    assert!(
        shown["screen"].as_str().unwrap().contains("notes.md"),
        "{shown}"
    );
    world.host.advance(60);
    let prompt = world
        .agent
        .holds_prompt(&woken, PromptBy::Keyboard, "notes.md", world.host.now());
    let engine = world.engine();
    let told = engine.prompt_typed(&woken.to_string(), &secret(), &prompt);
    assert!(told.is_some(), "the agent is told the ways to take it");
    let recorded = engine.answered(&woken.to_string(), &secret(), &key, &[prompt], None);
    assert_eq!(recorded.refusal(), None);
    let (_, answer) = question(world);
    assert_eq!(answer.expect("the answer").words, "notes.md");
    assert_eq!(code().starts, 1, "it went on in the same start");
}

/// A computer carries eight relays at once, over every connection, and a
/// relay that ends leaves its room; and an ask under an id that the
/// connection holds is left.
#[tokio::test]
async fn a_ninth_relay_is_refused_as_busy() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let (mut one, mut two) = (computer.desk(), computer.desk());
    for at in 0..AT_ONCE {
        let desk = if at % 2 == 0 { &mut one } else { &mut two };
        let mut page = Page::new(&relay(at), &place);
        desk.asked(page.asked.clone());
        let (name, offered) = frame(desk).await;
        assert_eq!(name, "v10.RelayOffered", "{offered}");
        page.open(&offered).line(desk).await;
    }
    let ninth = Page::new(&relay(9), &place).asked;
    assert_eq!(refusal(&computer, ninth.clone()).await, "busy");

    // Its connection drops, and its relays with it.
    drop(one);
    while computer.relays.room.available_permits() < AT_ONCE / 2 {
        sleep(Duration::from_millis(5)).await;
    }
    two.asked(Page::new(&relay(1), &place).asked);
    two.left(&relay(3));
    while computer.relays.room.available_permits() < AT_ONCE / 2 + 1 {
        sleep(Duration::from_millis(5)).await;
    }
    two.asked(ninth);
    let (name, args) = frame(&mut two).await;
    assert_eq!(
        (name.as_str(), &args["relay"]),
        ("v10.RelayOffered", &json!(relay(9))),
        "the ask under a held id is left, and the relay left says nothing"
    );
}

/// flume host's stop, a line that does not open, a ledger that can't be
/// read any more and a member whose key stands no more each end a relay for
/// its own reason.
#[tokio::test]
async fn a_relay_ends_for_its_own_reason() {
    let computer = Computer::new();
    let (place, _) = computer.fix("one");
    let mut desk = computer.desk();
    let mut page = Page::new(&relay(1), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    page.open(&offered).line(&mut desk).await;
    let ends = desk.stop();
    let [end] = ends.as_slice() else {
        panic!("{ends:?}")
    };
    let end: Value = serde_json::from_str(end).unwrap();
    assert_eq!(end["name"], "v10.RelayEnded");
    assert_eq!(
        end["args"],
        json!({ "relay": relay(1), "reason": "stopped" })
    );

    let mut desk = computer.desk();
    let mut page = Page::new(&relay(2), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    let mut open = page.open(&offered);
    open.line(&mut desk).await;
    desk.keys(&relay(2), 9, seal::written(&[0; 32]));
    let (name, args) = frame(&mut desk).await;
    assert_eq!(
        (name.as_str(), &args["reason"]),
        ("v10.RelayEnded", &json!("seal"))
    );

    for (at, why, reason) in [
        (3, Unstanding::Ledger("no head".into()), "ledger"),
        (4, Unstanding::Touch, "permission"),
    ] {
        *computer.members.0.lock().unwrap() = Ok(());
        let mut page = Page::new(&relay(at), &place);
        desk.asked(page.asked.clone());
        let (_, offered) = frame(&mut desk).await;
        page.open(&offered).line(&mut desk).await;
        *computer.members.0.lock().unwrap() = Err(why);
        tokio::time::pause();
        tokio::time::advance(CHECKED_EVERY * 2).await;
        let (name, args) = frame(&mut desk).await;
        tokio::time::resume();
        assert_eq!(
            (name.as_str(), &args["reason"]),
            ("v10.RelayEnded", &json!(reason))
        );
    }
    let said = computer.said.lock().unwrap().clone();
    assert!(
        matches!(said.as_slice(), [line] if line.contains("no head")),
        "{said:?}"
    );
}
