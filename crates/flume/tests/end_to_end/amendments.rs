//! `flume amend` through flume's own command line and flume host: a whole
//! amendment from a file with the published answer, a person's own, and
//! what status and flume's store then hold
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).

use super::*;

/// The whole amendment whose id is `digit` over, following that of
/// `follows`.
fn amendment(digit: &str, follows: Option<&str>) -> Value {
    json!({
        "id": digit.repeat(32),
        "follows": follows.map(|digit| digit.repeat(32)),
        "made_by": "f".repeat(32),
        "claims": [{
            "claim": "a-lock-is-one-files@5ae0c91b7d24",
            "replaces": "a-lock-is-one-files@4f0d6b7c8a91",
        }],
        "words": "Lock the file, and not its folder.\n\nKeep the lock until the write ends.\n",
        "change": "Take the lock on the file.",
    })
}

/// A scratch host with a repository, and the kinds that its launches carry.
struct Amended {
    host: Host,
    repository: Repository,
    kinds: String,
}

impl Amended {
    fn new(label: &str, queue: Option<&str>) -> Amended {
        let host = Host::new(label);
        let kinds = kinds_file(&host, false);
        Amended {
            host,
            repository: repository(label, queue),
            kinds,
        }
    }

    fn run(&self, words: &[&str]) -> Ran {
        self.host.stand_in(&self.repository.dir, words, &[])
    }

    fn launch(&self, kind: &str, name: &str) {
        let launched = self.run(&[
            "launch",
            "--kind",
            kind,
            "--name",
            name,
            "--kinds",
            &self.kinds,
            "--recipient",
            "ops",
            "--json",
        ]);
        assert_eq!(launched.code, 0, "{}", launched.text);
    }

    /// The file that holds `amendment`.
    fn file(&self, amendment: &Value) -> String {
        let file = self.host.scratch.path("amendment.json");
        std::fs::write(&file, amendment.to_string()).expect("the amendment");
        file.to_string_lossy().into_owned()
    }

    /// `flume amend <place> --amendment <file>`, with `more` words.
    fn amend(&self, place: &str, amendment: &Value, more: &[&str]) -> Ran {
        let file = self.file(amendment);
        let words = ["amend", place, "--amendment", &file];
        self.run(&[&words, more].concat())
    }

    /// The place as status gives it.
    fn status(&self, place: &str) -> Value {
        let status = answered(&self.run(&["status", place, "--json"]), 0);
        status["status"]["places"][0].clone()
    }

    /// Drops the fix `name`, whose agent ended.
    fn drop(&self, name: &str) {
        let place = self.host.place_of(&self.repository, name);
        self.host.end_agent(&place, "code", 1);
        let dropped = self.run(&["drop", name, "--json"]);
        assert_eq!(dropped.code, 0, "{}", dropped.text);
    }
}

#[test]
fn amend_keeps_a_whole_amendment_and_answers_in_the_published_form() {
    // One file, given twice, is kept once and answered alike; status gives
    // its object unchanged.
    let of = Amended::new("amend-whole", Some(STAND_IN_QUEUE));
    of.launch("fix", "one");
    let (first, second) = (amendment("a", None), amendment("b", Some("a")));
    let kept = json!({"answer": "kept", "queued": false});
    assert_eq!(
        answered(&of.amend("fix--one", &first, &["--json"]), 0),
        kept
    );
    for _ in 0..2 {
        let ran = of.amend("fix--one", &second, &["--json"]);
        assert_eq!(answered(&ran, 0), kept);
    }
    assert_eq!(of.status("fix--one")["amendments"], json!([first, second]));

    // From standard input, which the command's own process reads.
    let third = amendment("c", Some("b"));
    let ran = of.host.stand_in_reading(
        &of.repository.dir,
        &["amend", "fix--one", "--amendment", "-", "--json"],
        &[],
        Path::new(&of.file(&third)),
    );
    assert_eq!(answered(&ran, 0), kept);
    let status = of.status("fix--one");
    assert_eq!(status["amendments"], json!([first, second, third]));

    // Work that ended, while the host still holds its place, since its agent
    // ends only where a person ran it.
    let dropped = of.run(&["drop", "fix--one", "--force", "--json"]);
    assert!(dropped.text.contains("is over"), "{}", dropped.text);
    let ran = of.amend("fix--one", &amendment("d", None), &["--json"]);
    let ended = json!({"answer": "refused", "reason": "ended"});
    assert_eq!(answered(&ran, 1), ended);

    // A base place runs no agent of a unit.
    let kinds = of.host.scratch.path("kinds/base.toml");
    std::fs::write(
        &kinds,
        "[kinds.train]\nversion = 1\nbranch = \"train\"\nlands = true\nstages = []\n",
    )
    .expect("the declaration");
    let of = Amended {
        kinds: kinds.to_string_lossy().into_owned(),
        ..of
    };
    of.launch("train", "spring");
    let ran = of.amend("train--spring", &first, &["--json"]);
    let none = json!({"answer": "not_kept", "reason": "no_agent"});
    assert_eq!(answered(&ran, 1), none);
    let ran = of.amend("train--spring", &first, &[]);
    assert_eq!(ran.code, 1, "{}", ran.text);
    assert!(
        ran.text.contains("it is a base place, which runs no agent"),
        "{}",
        ran.text
    );
}

#[test]
fn amend_says_that_queued_work_can_land_without_it() {
    // The merge queue holds the submission open, so the work stays queued
    // for both forms of the answer.
    let host = Host::new("amend-queued");
    let kinds = kinds_file(&host, true);
    let repository = repository("amend-queued", Some(HOLDING_QUEUE));
    let log = host.scratch.path("queue.log");
    let env = [(QUEUE_LOG, log.to_str().expect("the record's path"))];
    let run = |words: &[&str]| host.stand_in(&repository.dir, words, &env);
    let launched = run(&[
        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
    ]);
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    commit_in(&place, "code.txt");
    let settles = host.flume_host_settles_of(&place);
    host.end_agent(&place, "code", 1);
    host.until_flume_host_settled(
        &place,
        settles,
        || held_of(&host, &place)["submission"]["submits"].as_u64() == Some(1),
        Duration::from_secs(30),
    );

    let file = host.scratch.path("amendment.json");
    let amend = |given: &Value, more: &[&str]| {
        std::fs::write(&file, given.to_string()).expect("the amendment");
        let file = file.to_str().expect("a path");
        run(&[&["amend", "fix--one", "--amendment", file], more].concat())
    };
    let ran = amend(&amendment("a", None), &["--json"]);
    let queued = json!({"answer": "kept", "queued": true});
    assert_eq!(answered(&ran, 0), queued);
    let ran = amend(&amendment("b", Some("a")), &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let printed = format!(
        "kept the amendment {}: no agent has it: the work is in the merge queue and can land without it",
        "b".repeat(32)
    );
    assert!(ran.text.contains(&printed), "{}", ran.text);
}

#[test]
fn a_refusal_with_no_published_reason_is_flumes_own_answer() {
    // A place that flume does not hold is no fault of the amendment, so the
    // answer is flume's own, whose one key is `refused`.
    let of = Amended::new("amend-refused", None);
    let ran = of.amend("fix--none", &amendment("a", None), &["--json"]);
    let answer = answered(&ran, 1);
    let keys: Vec<&String> = answer.as_object().expect("an object").keys().collect();
    assert_eq!(keys, ["refused"], "{answer}");
    assert!(
        answer["refused"]["refusal"]["reason"].is_string(),
        "{answer}"
    );
}

#[test]
fn a_person_amends_a_place_and_status_gives_it() {
    // The place waits for room, so its first agent gets each amendment in
    // its prompt.
    let of = Amended::new("amend-person", None);
    of.host.configure("[host]\nmax_agents = 1\n");
    of.launch("fix", "one");
    of.launch("fix", "two");
    let waits = of.status("fix--two");
    assert!(waits["agent"].is_null(), "an agent runs: {waits}");

    let ran = of.run(&[
        "amend",
        "fix--two",
        "--claim",
        "a-lock-is-one-files@5ae0c91b7d24",
        "--replaces",
        "a-lock-is-one-files@4f0d6b7c8a91",
        "--claim",
        "a-write-is-whole@0c91b7d245ae",
        "--replaces",
        "a-write-is-whole@d6b7c8a914f0",
        "--change",
        "Take the lock on the file.",
        "Lock the file, and not its folder.",
    ]);
    // The id that an answer names, once it says who gets the amendment.
    let id_of = |ran: &Ran| {
        assert_eq!(ran.code, 0, "{}", ran.text);
        assert!(
            ran.text.contains("the next agent gets it in its prompt"),
            "{}",
            ran.text
        );
        let after = ran
            .text
            .split_once("kept the amendment ")
            .expect("its id")
            .1;
        after.split(':').next().expect("its id").to_string()
    };
    let first = id_of(&ran);
    let again = [
        "amend",
        "fix--two",
        "--claim",
        "a-write-is-whole@91b7d245ae0c",
        "--replaces",
        "a-write-is-whole@0c91b7d245ae",
        "--change",
        "Write the file at once.",
        "Write the whole file at once.",
    ];
    let second = id_of(&of.run(&again));
    assert_ne!(first, second);
    let status = of.status("fix--two");
    let kept = status["amendments"].as_array().expect("the amendments");
    let read = |field: &str| kept.iter().map(|of| of[field].clone()).collect::<Vec<_>>();
    assert_eq!(read("id"), [json!(first), json!(second)]);
    assert_eq!(read("made_by"), [json!(null), json!(null)]);
    assert_eq!(read("follows"), [json!(null), json!(first)]);
    assert_eq!(kept[0]["claims"].as_array().map(Vec::len), Some(2));

    // The same command with its id keeps nothing twice.
    let ran = of.run(&[&again[..], &["--id", &second]].concat());
    assert_eq!(id_of(&ran), second);
    assert_eq!(of.status("fix--two")["amendments"], json!(kept));
}

#[test]
fn store_gives_the_amendments_of_a_removed_place() {
    // The store keeps a place's events once the computer lets go of it, so
    // its document gives the amendments whole and in their order.
    let of = Amended::new("amend-store", None);
    of.launch("fix", "one");
    let store_id = of.status("fix--one")["store_id"].clone();
    let given = [amendment("a", None), amendment("b", Some("a"))];
    for each in &given {
        answered(&of.amend("fix--one", each, &["--json"]), 0);
    }
    of.drop("fix--one");
    let place = of.host.place_of(&of.repository, "fix--one");
    let until = std::time::Instant::now() + Duration::from_secs(60);
    while common::held::held_in(&of.host.state(), of.host.drives(), &place).is_some() {
        assert!(
            std::time::Instant::now() < until,
            "the host still holds the place: {}",
            of.host.flume_host_said()
        );
        for recipient in ["ops", CALLER] {
            let inbox = ["inbox", "--recipient", recipient, "--confirm", "--json"];
            let inbox = of.run(&inbox);
            assert_eq!(inbox.code, 0, "{}", inbox.text);
        }
        let settled = of.run(&["settle", "--json"]);
        assert_eq!(settled.code, 0, "{}", settled.text);
    }
    let document = answered(&of.run(&["store", "--json"]), 0);
    let store = local_store(&document);
    let places = store["places"].as_array().expect("the places");
    let removed = places.iter().find(|place| place["id"] == store_id);
    let removed = removed.unwrap_or_else(|| panic!("no such place: {document}"));
    assert_eq!(removed["amendments"], json!(given));
}
