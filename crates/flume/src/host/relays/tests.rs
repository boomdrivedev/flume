//! The relays of one connection, over the fakes: each check's refusal in
//! the form's words, a whole relay with a page that holds the browser's
//! half of the keys, its ends, the bound on how many run at once, and that
//! nothing it carried is said or kept. The member's check and the host's
//! signature are the test's own, each key made for the test.

use super::seal::{Opening, Sealing};
use super::*;
use ed25519_dalek::{Signer as _, SigningKey, VerifyingKey};
use flume_conformance::engine::world::{
    launch, launched, patch_that_hibernates, World, REPOSITORY,
};
use flume_core::KEEP_OPEN;
use flume_fakes::FakeAgent;
use flume_seams::{
    Carry, EndHeld, EndOf, Host as _, Identity, Launch, PromptBy, StageState, StopKind,
};
use serde_json::{json, Value};
use weir_attach::{write_attachment, Attachment, HostKey, KeyError, KeyName, KeyStore, Origin};

const ORIGIN: &str = "https://boomdrive.example";
const DRIVE: &str = "atlas";
const NOW: i64 = 1_798_488_000;

/// A store of keys that holds none: nothing here reads the host's key.
struct NoKeys;

impl KeyStore for NoKeys {
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        unreachable!("a relay keeps no key")
    }

    fn read<'a>(
        &'a self,
        _: &'a KeyName,
        _: &'a weir_bounded::Halt,
    ) -> crate::host::attach::KeyRead<'a> {
        unreachable!("a relay reads no key of the host around weir")
    }
}

/// The id of the relay `at`, in the form the cloud makes one.
fn relay(at: usize) -> String {
    format!("0000000{at}-0000-4000-8000-000000000000")
}

/// Signs as the host, by a key made for these tests.
struct TestHost(SigningKey);

impl SignsOffers for TestHost {
    fn signs(&self) -> bool {
        true
    }

    fn sign<'a>(
        &'a self,
        _: &'a Attached,
        offer: &'a Offer,
    ) -> BoxFuture<'a, Result<Signed, String>> {
        let host = self.0.verifying_key().to_bytes();
        let context = offer.context(&host);
        let signature = self.0.sign(&context).to_bytes();
        Box::pin(async move { Ok(Signed { context, signature }) })
    }
}

/// Answers each check of a member as a test says.
struct Says(Mutex<Result<(), Unstanding>>);

impl Members for Says {
    fn stand<'a>(&'a self, _: &'a Attached, _: &'a Asked) -> BoxFuture<'a, Result<(), Unstanding>> {
        let says = self.0.lock().unwrap().clone();
        Box::pin(async move { says })
    }
}

/// A computer attached to the drive `atlas`, its places over the fakes.
struct Computer {
    world: Arc<World>,
    members: Arc<Says>,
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
                host_id: "host-1".into(),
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
        let relays = Relays::new(
            cores,
            Arc::new(TestHost(SigningKey::from_bytes(&[7; 32]))),
            members.clone(),
        )
        .with_now(Arc::new(|| NOW));
        Computer {
            world,
            members,
            relays,
            attached: Attached {
                account: "acct-1".into(),
                host_toml,
                keys: Arc::new(NoKeys),
                labels: crate::host::attach::labels().expect("the calls' labels"),
                written: Default::default(),
                stirs: Arc::default(),
            },
            tasks: Tasks::new(),
            said: Arc::default(),
            _folder: folder,
        }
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
        let host = SigningKey::from_bytes(&[7; 32]).verifying_key().to_bytes();
        let offer = Offer {
            origin: ORIGIN.into(),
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
    terminal.set_screen(&agent, Some("secret-screen"));
    terminal.log.clear();
    let mut page = Page::new(&relay(1), &place);
    let mut desk = computer.desk();
    desk.asked(page.asked.clone());
    let (name, offered) = frame(&mut desk).await;
    assert_eq!(name, "v10.RelayOffered", "{offered}");
    let mut open = page.open(&offered);
    assert_eq!(open.line(&mut desk).await["screen"], "secret-screen");

    open.say(&mut desk, json!({ "text": "secret-typed" }));
    let shown = open.line(&mut desk).await;
    assert_eq!(shown["screen"], "secret-screen\nsecret-typed");
    open.say(&mut desk, json!({ "keys": ["enter"] }));
    assert_eq!(open.line(&mut desk).await["screen"], "secret-screen");
    assert_eq!(
        terminal.sent_to(&agent).last().map(String::as_str),
        Some("secret-typed")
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
    assert!(!held.contains("secret-"), "{held}");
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

    let unsigned = Computer {
        relays: Relays {
            signer: Arc::new(Unsigned),
            ..computer.relays.clone()
        },
        ..computer
    };
    assert_eq!(refusal(&unsigned, asked).await, "terminal");
    let terminals: Value = serde_json::from_str(&unsigned.relays.terminals_frame()).unwrap();
    assert_eq!(terminals["name"], "v10.Terminals");
    assert_eq!(terminals["args"], json!({ "relays": false }));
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

/// flume host's stop, a line that does not open and a member whose key
/// stands no more each end a relay for its own reason.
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

    let mut page = Page::new(&relay(3), &place);
    desk.asked(page.asked.clone());
    let (_, offered) = frame(&mut desk).await;
    page.open(&offered).line(&mut desk).await;
    *computer.members.0.lock().unwrap() = Err(Unstanding::Touch);
    tokio::time::pause();
    tokio::time::advance(CHECKED_EVERY * 2).await;
    let (name, args) = frame(&mut desk).await;
    assert_eq!(
        (name.as_str(), &args["reason"]),
        ("v10.RelayEnded", &json!("permission"))
    );
}
