//! The amendments that a stand-in cloud sends on an account's socket: kept
//! in their order with the places of the fakes, answered by their ids in the
//! published form, and asked for only from a cloud that knows them
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session,
//! each-tool-offers-only-schema-versions-the-cloud-speaks,
//! no-tool-repeats-a-secret-or-a-private-name).

use super::*;

const TOKEN: &str = "ghp_0123456789abcdefghijABCDEFGHIJ012345";

const NEW: &str = "Lock the file, and not its folder.";

/// The published amendment whose id is `digit` over, following that of
/// `follows`.
fn amendment(digit: &str, follows: Option<&str>) -> Value {
    serde_json::json!({
        "id": digit.repeat(32),
        "follows": follows.map(|digit| digit.repeat(32)),
        "made_by": "f".repeat(32),
        "claims": [{
            "claim": "a-lock-is-one-files@5ae0c91b7d24",
            "replaces": "a-lock-is-one-files@4f0d6b7c8a91",
        }],
        "words": NEW,
        "change": "Take the lock on the file.",
    })
}

/// The cloud's frame that sends `amendment` for the place `place` of
/// `drive`, under a new id.
fn sent(drive: &str, place: &str, amendment: &Value) -> Act {
    let args = serde_json::json!({ "drive": drive, "place": place, "amendment": amendment });
    flume_host_socket::check("v10.Amendment", &args).expect("an amendment of the cloud's");
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v10.Amendment",
        "args": args,
    });
    Act::Send(Message::text(frame.to_string()))
}

/// Each `v10` frame of the connection that `texts` holds which is named
/// `name`, its id and its args, the args held to their file.
fn frames(texts: &[String], name: &str) -> Vec<(String, Value)> {
    let read = |text: &String| serde_json::from_str::<Value>(text).expect("a frame");
    let named = texts.iter().map(read).filter(|frame| frame["name"] == name);
    let checked = named.map(|frame| {
        let keys: Vec<&String> = frame.as_object().expect("an object").keys().collect();
        assert_eq!(keys, ["id", "name", "args"], "{frame}");
        flume_host_socket::check(name, &frame["args"]).unwrap_or_else(|why| panic!("{why}"));
        let id = frame["id"].as_str().expect("its id").to_string();
        (id, frame["args"].clone())
    });
    checked.collect()
}

/// A host whose account `acct-1` names the drive `atlas`, its socket open to
/// a stand-in cloud that names the versions `spoken`.
struct Amending {
    world: Arc<World>,
    cloud: StandIn,
    host: ScratchHost,
    changed: watch::Sender<u64>,
}

/// A world of the drive `atlas`, over which a caller keeps watch.
fn of_atlas() -> World {
    let world = World::new();
    world.host.set_attached_drives(&["atlas"]);
    world.drives.open("atlas");
    world.keep_watch();
    world
}

impl Amending {
    async fn over(label: &str, world: World, spoken: &[i64]) -> Amending {
        let (world, cloud) = (Arc::new(world), StandIn::start().await);
        cloud.greet(vec![spoken_frame(spoken)]);
        let host = ScratchHost::new(label);
        host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
        let (changed, _carried) = host.carry(&world);
        until("the socket", Duration::from_secs(5), || {
            cloud.texts().first().cloned()
        })
        .await;
        host.read_all(&cloud).await;
        Amending {
            world,
            cloud,
            host,
            changed,
        }
    }

    /// The answers read on `connection`, each its amendment's first digit
    /// and what it says, once there are `count`.
    async fn answers(&self, connection: usize, count: usize) -> Vec<(String, Value)> {
        let read = || frames(&self.cloud.texts_of(connection), "v10.AmendmentAnswered");
        let read = until_held("the answers", || {
            let read = read();
            (read.len() >= count).then_some(read)
        })
        .await;
        assert_eq!(read.len(), count, "{read:?}");
        let of = |(_, args): (String, Value)| {
            assert_eq!(args["drive"], "atlas");
            let id = args["amendment_id"].as_str().expect("its id");
            (id[..1].to_string(), args["answer"].clone())
        };
        read.into_iter().map(of).collect()
    }

    /// What the place `id` keeps, as the published form.
    fn kept(&self, id: &PlaceId) -> Vec<Value> {
        let held = self.world.held(id).expect("the place");
        let kept = held.amendments.iter();
        kept.map(|of| serde_json::to_value(&of.amendment).expect("its JSON"))
            .collect()
    }
}

/// The fix `name` of the drive `atlas`, launched, and its id in the store.
fn fix(world: &World, name: &str) -> (PlaceId, String) {
    launched(&world.engine().launch(&Launch {
        drive: Some("atlas".into()),
        recipients: vec!["ops".into()],
        ..launch("fix", name, Some("x"))
    }))
    .unwrap_or_else(|error| panic!("the fix {name}: {error}"));
    let id = World::id("fix", name);
    let status = world.status(&id).expect("its status");
    (id, status.store_id.expect("its id in the store"))
}

/// The fix `id` delivered and settled until its submission is made.
fn delivered(world: &World, id: &PlaceId, name: &str) {
    world.commit(&format!("fix/{name}"), &["fix.rs"]);
    for _ in 0..3 {
        world.settle(id);
    }
}

fn kept(queued: bool) -> Value {
    serde_json::json!({ "answer": "kept", "queued": queued })
}

fn answer(answer: &str, reason: &str) -> Value {
    serde_json::json!({ "answer": answer, "reason": reason })
}

/// host-socket's "Two amendments from the cloud".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn amendments_from_the_cloud_are_kept_in_order() {
    let world = of_atlas();
    world.host.set_bound(Some(1));
    fix(&world, "one");
    let (id, place) = fix(&world, "two");
    let state = world.stage_state(&id, "code");
    assert_eq!(state, Some(StageState::WaitingForRoom));
    let of = Amending::over("amended-in-order", world, &[4, 10]).await;
    let given = [amendment("a", None), amendment("b", Some("a"))];
    for each in &given {
        of.cloud.act(sent("atlas", &place, each));
    }
    let answers = of.answers(0, 2).await;
    assert_eq!(
        answers,
        [("a".into(), kept(false)), ("b".into(), kept(false))]
    );
    assert_eq!(of.kept(&id), given);
    of.host.stop().await;
}

/// host-socket's "A drive of another account".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_of_a_drive_not_attached_is_left() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    let of = Amending::over("amended-elsewhere", world, &[4, 10]).await;
    of.cloud
        .act(sent("borealis", &place, &amendment("a", None)));
    let said = until_held("the line", || {
        let said = of.host.said_of("acct-1");
        let named = said.into_iter().filter(|line| line.contains(&place));
        let named: Vec<String> = named.collect();
        (!named.is_empty()).then_some(named)
    })
    .await;
    assert!(
        said.len() == 1 && said[0].contains("borealis"),
        "one line: {said:?}"
    );
    of.host.read_all(&of.cloud).await;
    assert_eq!(of.answers(0, 0).await, []);
    assert_eq!(of.kept(&id), Vec::<Value>::new());
    of.host.stop().await;
}

/// host-socket's "A place on another computer": its work goes on in the
/// drive's store, and this computer does not hold it.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_of_a_place_elsewhere_gets_no_answer() {
    let (world, other) = (of_atlas(), of_atlas());
    let (id, place) = fix(&other, "one");
    let events = other.drives.store("atlas").place(&place);
    assert!(events.expect("the store").is_some(), "the other's place");
    let made = other.drives.open("atlas").events();
    world.drives.open("atlas").commit_as_another_host(&made);
    let of = Amending::over("amended-other-host", world, &[4, 10]).await;
    assert!(of.world.held(&id).is_none(), "this host holds it");
    of.cloud.act(sent("atlas", &place, &amendment("a", None)));
    let line = until_held("the line", || {
        let mut said = of.host.said_of("acct-1").into_iter();
        said.find(|line| line.contains(&place))
    })
    .await;
    assert!(line.contains("this computer does not hold it"), "{line}");
    of.host.read_all(&of.cloud).await;
    assert_eq!(of.answers(0, 0).await, []);
    of.host.stop().await;
}

/// host-socket's "A place that the store does not know": the computer's copy
/// of the drive's store is behind, and later shows the place's end.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_of_a_place_the_store_does_not_know_gets_no_answer() {
    let (world, other) = (of_atlas(), of_atlas());
    let (id, place) = fix(&other, "one");
    let dropped = other.engine().drop_place(&id, true);
    assert_eq!(dropped.refusal(), None);
    let facts = other.drives.store("atlas").place(&place);
    let facts = facts.expect("the store").expect("the other's place");
    assert!(facts.ended.is_some(), "the other's store shows no end");
    let of = Amending::over("amended-behind", world, &[4, 10]).await;
    let given = amendment("a", None);
    of.cloud.act(sent("atlas", &place, &given));
    let lines = || {
        let said = of.host.said_of("acct-1").into_iter();
        let named = said.filter(|line| line.contains(&place));
        named.collect::<Vec<String>>()
    };
    let said = until_held("the line", || {
        let said = lines();
        (!said.is_empty()).then_some(said)
    })
    .await;
    assert_eq!(said.len(), 1, "one line: {said:?}");
    for part in ["does not know the place", &"a".repeat(32)] {
        assert!(said[0].contains(part), "{said:?}");
    }
    assert!(!said[0].contains(NEW), "{said:?}");
    of.host.read_all(&of.cloud).await;
    assert_eq!(of.answers(0, 0).await, []);
    assert!(!of.cloud.ended(0), "the socket closed");

    // The copy catches up, and the cloud sends the amendment again.
    let made = other.drives.open("atlas").events();
    of.world.drives.open("atlas").commit_as_another_host(&made);
    of.cloud.act(sent("atlas", &place, &given));
    let ended = ("a".to_string(), answer("refused", "ended"));
    assert_eq!(of.answers(0, 1).await, [ended]);
    assert_eq!(lines().len(), 1, "an answer says no line");
    of.host.stop().await;
}

/// host-socket's "Each answer", and "An answer to an amendment read by its
/// schema", which [`frames`] holds each answer to.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_answer_to_an_amendment_goes_to_the_cloud() {
    let world = of_atlas();
    let (running, runs) = fix(&world, "running");
    let (submitted, queued) = fix(&world, "queued");
    world.queue.plan_submits(vec![Plan::Hold]);
    delivered(&world, &submitted, "queued");
    let (landed, lands) = fix(&world, "landed");
    world.keeps(&landed);
    delivered(&world, &landed, "landed");
    let (dropped, drops) = fix(&world, "dropped");
    world.keeps(&dropped);
    let answered = world.engine().drop_place(&dropped, true);
    assert_eq!(answered.refusal(), None);
    let of = Amending::over("amended-each", world, &[4, 10]).await;
    let asked = [&runs, &queued, &lands, &drops];
    for (digit, place) in ["a", "b", "c", "d"].into_iter().zip(asked) {
        of.cloud.act(sent("atlas", place, &amendment(digit, None)));
    }
    let expected = [
        ("a", kept(false)),
        ("b", kept(true)),
        ("c", answer("refused", "landed")),
        ("d", answer("refused", "ended")),
    ];
    let expected = expected.map(|(digit, answer)| (digit.to_string(), answer));
    assert_eq!(of.answers(0, 4).await, expected);
    assert_eq!(of.kept(&running), [amendment("a", None)]);
    assert_eq!(of.kept(&submitted), [amendment("b", None)]);
    of.host.stop().await;
}

/// host-socket's "Sent again on the next connection".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_sent_again_is_answered_again() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    world.queue.plan_submits(vec![Plan::Hold]);
    delivered(&world, &id, "one");
    let of = Amending::over("amended-again", world, &[4, 10]).await;
    let given = amendment("a", None);
    of.cloud.act(sent("atlas", &place, &given));
    of.cloud.act(Act::Drop);
    until("the next connection", Duration::from_secs(120), || {
        (of.cloud.connections() == 2 && !of.cloud.texts_of(1).is_empty()).then_some(())
    })
    .await;
    of.cloud.act(sent("atlas", &place, &given));
    assert_eq!(of.answers(1, 1).await, [("a".to_string(), kept(true))]);
    assert_eq!(of.kept(&id), std::slice::from_ref(&given));

    // The place landed, and the host let go of it.
    of.world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    for _ in 0..4 {
        of.world.settle(&id);
        of.world.confirm_all();
        of.world.engine().settle(None);
    }
    assert!(of.world.held(&id).is_none(), "the host holds the place");
    of.cloud.act(sent("atlas", &place, &given));
    let again = ("a".to_string(), kept(true));
    assert_eq!(of.answers(1, 2).await, [again.clone(), again]);
    let store = of.world.drives.store("atlas");
    let facts = store.place(&place).expect("the store").expect("the place");
    assert_eq!(facts.amendments.len(), 1, "the store holds it once");
    of.cloud.act(sent("atlas", &place, &amendment("b", None)));
    let newest = of.answers(1, 3).await.pop();
    assert_eq!(newest, Some(("b".to_string(), answer("refused", "landed"))));
    of.host.stop().await;
}

/// host-socket's "One that is not kept, and the next".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_not_kept_is_answered_and_the_next_is_kept() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    let of = Amending::over("amended-next", world, &[4, 10]).await;
    let mut secret = amendment("a", None);
    secret["words"] = format!("Use {TOKEN} for it.").into();
    let last = amendment("c", None);
    for each in [&secret, &amendment("b", Some("a")), &last] {
        of.cloud.act(sent("atlas", &place, each));
    }
    let expected = [
        ("a", answer("not_kept", "secret_in_words")),
        ("b", answer("not_kept", "follows")),
        ("c", kept(false)),
    ];
    let expected = expected.map(|(digit, answer)| (digit.to_string(), answer));
    assert_eq!(of.answers(0, 3).await, expected);
    assert_eq!(of.kept(&id), [last]);
    let said = [of.host.said(), of.world.host.logged.calls()].concat();
    let texts = of.cloud.texts_of(0);
    for line in said.iter().chain(&texts) {
        assert!(!line.contains(TOKEN), "a line holds the token");
    }
    of.host.stop().await;
}

/// host-socket's "A store that refuses the commit".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendment_the_store_refuses_gets_no_answer() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    let store = world.drives.open("atlas");
    store.refuse_holding("v10.AmendmentKept", Some("the disk is full"));
    let of = Amending::over("amended-refused", world, &[4, 10]).await;
    let given = amendment("a", None);
    of.cloud.act(sent("atlas", &place, &given));
    let line = until_held("the line", || {
        let mut said = of.host.said_of("acct-1").into_iter();
        said.find(|line| line.contains(&place))
    })
    .await;
    assert!(line.contains(&"a".repeat(32)), "{line}");
    assert!(line.contains("the disk is full"), "{line}");
    assert!(!line.contains(NEW), "{line}");
    of.host.read_all(&of.cloud).await;
    assert_eq!(of.answers(0, 0).await, []);
    assert!(!of.cloud.ended(0), "the socket closed");

    store.refuse_holding("v10.AmendmentKept", None);
    of.cloud.act(sent("atlas", &place, &given));
    assert_eq!(of.answers(0, 1).await, [("a".to_string(), kept(false))]);
    assert_eq!(of.kept(&id), [given]);
    of.host.stop().await;
}

/// No line about an amendment holds more of it than its id: not of one that
/// is kept, not of one that is refused, and not of one that no answer goes
/// for.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_amendments_log_line_names_its_id_alone() {
    let world = of_atlas();
    let (_, place) = fix(&world, "one");
    let of = Amending::over("amended-lines", world, &[4, 10]).await;
    let follows = amendment("b", Some("9"));
    let mut named = amendment("a", None);
    named["words"] = format!("{NEW} Read /home/ann/notes.md first.").into();
    of.cloud.act(sent("atlas", &place, &named));
    of.cloud.act(sent("atlas", &place, &follows));
    of.cloud
        .act(sent("borealis", &place, &amendment("c", None)));
    of.answers(0, 2).await;
    let said = until_held("the line of the last", || {
        let said = [of.host.said(), of.world.host.logged.calls()].concat();
        let last = said.iter().any(|line| line.contains(&"c".repeat(32)));
        last.then_some(said)
    })
    .await;
    let refused = said.iter().filter(|line| line.contains(&"b".repeat(32)));
    assert_eq!(refused.count(), 1, "{said:?}");
    for line in &said {
        for part in [NEW, "notes.md", "Take the lock", "a-lock-is-one-files"] {
            assert!(!line.contains(part), "{line}");
        }
    }
    of.host.stop().await;
}

/// host-socket's "An amendment right after the spoken versions" and "A cloud
/// that does not name version 10".
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_host_that_answers_an_amendment_has_said_that_it_takes_them() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    let every: Vec<i64> = (1..=10).collect();
    let of = Amending::over("amended-said", world, &every).await;
    of.cloud.act(Act::Send(spoken_frame(&every)));
    of.cloud.act(sent("atlas", &place, &amendment("a", None)));
    of.answers(0, 1).await;
    let names = |connection: usize| -> Vec<String> {
        let texts = of.cloud.texts_of(connection);
        let names = names_of(&texts).into_iter();
        names.filter(|name| name.starts_with("v10.")).collect()
    };
    let in_order = ["v10.Terminals", "v10.Amendments", "v10.AmendmentAnswered"];
    assert_eq!(names(0), in_order);
    let told = |connection| frames(&of.cloud.texts_of(connection), "v10.Amendments");
    let first = told(0);
    assert_eq!(first[0].1, serde_json::json!({ "takes": true }));
    of.cloud.act(Act::Drop);
    let next = until("the next connection's", Duration::from_secs(120), || {
        let next = (of.cloud.connections() == 2).then(|| told(1))?;
        (!next.is_empty()).then_some(next)
    })
    .await;
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].1, first[0].1);
    assert_ne!(next[0].0, first[0].0, "the id of each");
    of.host.stop().await;

    // One that names no version 10 reads none, and its amendment is left.
    let world = of_atlas();
    let (other, place) = fix(&world, "one");
    let nine: Vec<i64> = (1..=9).collect();
    let of = Amending::over("amended-nine", world, &nine).await;
    of.cloud.act(sent("atlas", &place, &amendment("a", None)));
    of.host.read_all(&of.cloud).await;
    assert_eq!(names_of_ten(&of.cloud.texts_of(0)), Vec::<String>::new());
    let said = of.host.said_of("acct-1");
    let left = said.iter().filter(|line| line.contains(&place));
    assert_eq!(left.count(), 1, "{said:?}");
    assert_eq!(id, other);
    assert_eq!(of.kept(&other), Vec::<Value>::new());
    of.host.stop().await;
}

/// The names of the frames of version 10 among `texts`.
fn names_of_ten(texts: &[String]) -> Vec<String> {
    let names = names_of(texts).into_iter();
    names.filter(|name| name.starts_with("v10.")).collect()
}

/// host-socket's "An older cloud, then a newer one": such a cloud names
/// version 10 and closes at the message that it does not know.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_older_cloud_closes_at_the_message_and_a_restart_mends_it() {
    let world = of_atlas();
    let (id, place) = fix(&world, "one");
    let of = Amending::over("amended-older", world, &[4, 10]).await;
    let told = frames(&of.cloud.texts_of(0), "v10.Amendments");
    assert_eq!(told.len(), 1);
    of.cloud.act(Act::Close(
        1008,
        "v10.Amendments is no message of the host's",
    ));
    until("the line", Duration::from_secs(5), || {
        of.host.said_of("acct-1").first().cloned()
    })
    .await;
    for _ in 0..10 {
        pass(Duration::from_secs(60)).await;
        settle(&of.changed);
    }
    pass(Duration::from_secs(1)).await;
    let said = of.host.said_of("acct-1");
    let closed = said.iter().filter(|line| line.contains("1008"));
    assert_eq!(closed.count(), 1, "{said:?}");
    assert_eq!(of.cloud.upgrades().len(), 1, "opens after the close");
    of.world.settle(&id);
    assert!(of.world.held(&id).is_some(), "the place goes on");
    let Amending {
        world, cloud, host, ..
    } = of;

    // flume host starts again, and the cloud is one that reads the message.
    host.stop().await;
    let again = ScratchHost::new("amended-newer");
    again.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    let (_changed, _carried) = again.carry(&world);
    until("the socket", Duration::from_secs(5), || {
        (cloud.connections() == 2 && !cloud.texts_of(1).is_empty()).then_some(())
    })
    .await;
    cloud.act(sent("atlas", &place, &amendment("a", None)));
    until_held("the answer", || {
        frames(&cloud.texts_of(1), "v10.AmendmentAnswered").pop()
    })
    .await;
    pass(Duration::from_secs(600)).await;
    assert!(!cloud.ended(1), "the socket closed");
    again.stop().await;
}
