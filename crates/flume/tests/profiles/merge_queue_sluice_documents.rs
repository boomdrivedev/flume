//! The merge-queue profile over sluice reading the documents sluice
//! `44e33d4` prints, which the pinned 0.93.2 never prints since it holds
//! no landing: a stand-in `sluice` under each test's scratch folder, and a
//! stand-in sluice host on a socket of the test's own, log each command
//! and ask, a line each, and answer from the fixtures under
//! `fixtures/sluice/`, whose `README.md` names the code each follows
//! (flume-reads-sluices-records-on-sluice-hosts-socket). The stand-in host
//! says hello as 0.122.0 and answers the reads `overview`, `status` and
//! `inbox` with their fixture as `output`, the `confirm` ask, a change, with
//! a line while it waits and then `confirm.json` as `output`
//! (residents-ask-each-other-by-socket), and the `submit` ask, which it
//! logs as the line it was asked, with `submit.json` as
//! `submitted.output` (a-worktree-names-its-one-submitter).

use crate::common::*;
use flume::profiles::merge_queue::sluice::{Sluice, HELD_UNSAID};
use flume_seams::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Where the fixtures are.
const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/profiles/fixtures/sluice"
);

/// The words the forge gave for the refused landing, as the fixtures hold
/// them.
const FORGE: &str = "GH013: Repository rule violations found for refs/heads/main. Push cannot contain secrets: a GitHub Personal Access Token in src/config.rs:12";

/// A scratch repository and place, and the profile over a stand-in
/// `sluice` that answers from the fixtures it was given.
struct StandIn {
    repository: Repository,
    seam: Sluice,
    place: PlaceRef,
    log: PathBuf,
}

impl StandIn {
    /// The stand-in answering each command by the fixture named for it:
    /// each `(answer, fixture)` copies `fixture` as the answer the
    /// stand-in gives under `answer`, `overview.json`, `status-<branch
    /// with / as ->.json`, `inbox.json`, `confirm.json` or `submit.json`,
    /// the stand-in host answering the asks and the stand-in `sluice` the
    /// commands, `--version` naming the release the tree pins; any other
    /// command is refused in sluice's error document.
    fn new(answers: &[(&str, &str)]) -> StandIn {
        let repository = Repository::new("sluice-documents");
        let folder = repository.scratch.path("stand-in");
        let (bin, given) = (folder.join("bin"), folder.join("answers"));
        for dir in [&bin, &given] {
            fs::create_dir_all(dir).expect("the stand-in's folders");
        }
        for (answer, fixture) in answers {
            fs::copy(format!("{FIXTURES}/{fixture}"), given.join(answer)).expect("a fixture");
        }
        let log = folder.join("asked");
        let program = bin.join("sluice");
        fs::write(
            &program,
            format!(
                r#"#!/bin/sh
printf '%s\n' "$*" >>'{log}'
answers='{answers}'
case "$*" in
  "--version") echo "sluice 0.122.0"; exit 0 ;;
  "submit "*" --no-wait --json") file=submit.json ;;
  "overview --json") file=overview.json ;;
  "status "*" --all --json") file="status-$(printf '%s' "$2" | tr / -).json" ;;
  *) file= ;;
esac
if [ -n "$file" ] && [ -f "$answers/$file" ]; then
  cat "$answers/$file"
  exit 0
fi
printf '{{"error": {{"kind": "refused", "message": "the stand-in answers no %s", "next": []}}}}\n' "$1"
exit 2
"#,
                log = log.display(),
                answers = given.display(),
            ),
        )
        .expect("the stand-in");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it runs");
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH");
        let host = host_of(&folder, &given, &log);
        let seam = Sluice::new()
            .with_env("PATH", Some(&path.to_string_lossy()))
            .with_env(
                "XDG_STATE_HOME",
                Some(&folder.join("state").to_string_lossy()),
            )
            .with_env("SLUICE_USER_SCRATCH", Some(&host.to_string_lossy()));
        let location = repository.scratch.path("places/fix--one");
        fs::create_dir_all(&location).expect("the place's folder");
        let place = PlaceRef {
            repository: repository.dir.to_string_lossy().into_owned(),
            location: location.to_string_lossy().into_owned(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        };
        StandIn {
            repository,
            seam,
            place,
            log,
        }
    }

    /// Each command the stand-in was asked, in order.
    fn asked(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// read-submission of `branches` at once.
    fn read(&self, branches: &[&str]) -> Vec<ReadAcross> {
        self.seam
            .read_submissions(&self.repository.dir.to_string_lossy(), branches)
    }

    /// Whether the stand-in was asked to wait, or for one submission's
    /// status by its number, which read nothing through a wait
    /// (the-merge-queue-seam-submits-and-reads-and-holds-no-wait).
    fn waited(&self) -> bool {
        self.asked().iter().any(|asked| {
            let mut words = asked.split_whitespace();
            match (words.next(), words.next()) {
                (Some("wait"), _) => true,
                (Some("status"), Some(second)) => second.parse::<u64>().is_ok(),
                (Some("submit"), _) => !asked.contains("--no-wait"),
                _ => false,
            }
        })
    }
}

/// A stand-in sluice host for the folder `folder`'s tests, its socket in
/// a short folder of its own, which it gives: at each connection it reads
/// the hello, answers with a version, then answers one read, `overview`
/// from `overview.json`, `status` of a target from `status-<target with /
/// as ->.json` and `inbox` from `inbox.json` in `answers`, logging it to `log`
/// as the command it stands for; a `confirm` of its keys, a change, with a
/// `stderr` line and then `confirm.json`, logged as `sluice confirm <keys>
/// --json` in the place; any other ask is an `error` line. Its thread ends
/// with the test's process.
fn host_of(folder: &std::path::Path, answers: &std::path::Path, log: &std::path::Path) -> PathBuf {
    use std::io::{BufRead, BufReader, Write};
    let state = folder.join("state/sluice");
    fs::create_dir_all(&state).expect("sluice's state folder");
    let user = crate::common::resident::user_scratch();
    let socket =
        flume::profiles::merge_queue::sluice::subscription::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(folder.join("state").into()),
            "SLUICE_USER_SCRATCH" => Some(user.clone().into()),
            _ => None,
        })
        .expect("the stand-in host's socket");
    let listener = std::os::unix::net::UnixListener::bind(&socket)
        .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
    let (answers, log) = (answers.to_path_buf(), log.to_path_buf());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut writer = stream.try_clone().expect("the connection");
            let mut lines = BufReader::new(stream).lines();
            let _hello = lines.next();
            writeln!(writer, r#"{{"version":"0.122.0","pid":1,"since":"now"}}"#).ok();
            let Some(Ok(line)) = lines.next() else {
                continue;
            };
            let ask: serde_json::Value = serde_json::from_str(&line).expect("an ask");
            let mut logged = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log)
                .expect("the log");
            if ask["ask"] == "submit" {
                writeln!(logged, "{line}").ok();
                let stdout = fs::read_to_string(answers.join("submit.json")).unwrap_or_default();
                let submitted =
                    serde_json::json!({"submitted": {"output": {"stdout": stdout, "code": 0}}});
                writeln!(writer, "{submitted}").ok();
                continue;
            }
            if ask["ask"] == "confirm" {
                let keys: Vec<&str> = ask["keys"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(serde_json::Value::as_str)
                    .collect();
                writeln!(logged, "confirm {} --json", keys.join(" ")).ok();
                let waiting = serde_json::json!({"stderr": "waiting: sluice host is making the confirmation (10s since it was asked)"});
                writeln!(writer, "{waiting}").ok();
                let stdout = fs::read_to_string(answers.join("confirm.json")).unwrap_or_default();
                let output = serde_json::json!({"output": {"stdout": stdout, "code": 0}});
                writeln!(writer, "{output}").ok();
                continue;
            }
            let (said, file) = match ask["ask"].as_str() {
                Some("overview") => ("overview --json".to_string(), "overview.json".to_string()),
                Some("inbox") => ("inbox --json".to_string(), "inbox.json".to_string()),
                Some("status") => {
                    let target = ask["target"].as_str().unwrap_or_default();
                    (
                        format!("status {target} --all --json"),
                        format!("status-{}.json", target.replace('/', "-")),
                    )
                }
                _ => {
                    writeln!(writer, r#"{{"error":"the stand-in answers no {line}"}}"#).ok();
                    continue;
                }
            };
            writeln!(logged, "{said}").ok();
            let output = match fs::read_to_string(answers.join(&file)) {
                Ok(stdout) => serde_json::json!({"output": {"stdout": stdout, "code": 0}}),
                Err(_) => serde_json::json!({"output": {
                    "stdout": format!(r#"{{"error": {{"kind": "refused", "message": "the stand-in answers no {said}", "next": []}}}}"#),
                    "code": 2,
                }}),
            };
            writeln!(writer, "{output}").ok();
        }
    });
    user
}

/// A submission of `branch` to main, number `id`, held with `words`, with
/// the `head` and the priority 0 that its record gives.
fn held(id: &str, branch: &str, words: &str, head: &str) -> SubmissionRead {
    SubmissionRead::Found {
        submission: Submission {
            id: id.into(),
            branch: branch.into(),
            target: "main".into(),
            state: SubmissionState::Held {
                words: words.into(),
            },
            request: None,
            head: Some(Revision::new(head)),
            priority: Some(0),
            branch_hold: None,
        },
    }
}

/// The heads of #7, of fix/one, and of #9, of train/x, in the records of
/// main.
const FIX_HEAD: &str = "f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1";
const TRAIN_HEAD: &str = "7a1b2c3d7a1b2c3d7a1b2c3d7a1b2c3d7a1b2c3d";

/// The moment a status begun now needs its answers by.
fn within() -> std::time::Instant {
    std::time::Instant::now() + std::time::Duration::from_secs(10)
}

/// The landing the inbox fixtures give, #6 on main.
fn landed() -> SubmissionOutcome {
    SubmissionOutcome::Landed {
        commit: Revision::new("1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d"),
    }
}

/// The merge-queue-profile spec's "The copies of a repository": the
/// profile gives the overview's `copies`, asking sluice host's overview
/// once (sluice-host-alone-fetches-and-only-when-an-act-asks).
#[test]
fn the_copies_of_a_repository_are_the_overviews() {
    let stand_in = StandIn::new(&[("overview.json", "overview-copies.json")]);
    assert_eq!(
        stand_in.seam.copies(&stand_in.repository.name()),
        CopiesRead::Read {
            copies: vec![RemoteCopy {
                remote: "origin".into(),
                began: Some("2026-12-12T10:00:00Z".into()),
                ended: Some("2026-12-12T10:00:02Z".into()),
                refused: None,
            }],
        }
    );
    assert_eq!(stand_in.asked(), vec!["overview --json".to_string()]);
}

/// The merge-queue-profile spec's "An overview with no copies": an
/// overview with no `copies`, as a sluice host older than its keeping of
/// them gives, could not be read, naming `copies`.
#[test]
fn an_overview_with_no_copies_could_not_be_read() {
    let stand_in = StandIn::new(&[("overview.json", "overview.json")]);
    match stand_in.seam.copies(&stand_in.repository.name()) {
        CopiesRead::CouldNotRead { reason } => assert!(reason.contains("copies"), "{reason}"),
        other => panic!("an overview with no copies read as {other:?}"),
    }
}

/// The merge-queue-profile spec's "A repository read once": the
/// submissions of a status and the copies come from one ask of sluice
/// host's overview, and a read of no branch asks no base's records
/// (a-host-fetches-only-for-an-act-even-under-load).
#[test]
fn a_repositorys_submissions_and_copies_are_read_from_one_overview() {
    let stand_in = StandIn::new(&[
        ("overview.json", "overview-copies.json"),
        ("status-main.json", "status-main.json"),
        ("status-train-x.json", "status-train-x.json"),
    ]);
    let repository = stand_in.repository.dir.to_string_lossy().into_owned();
    let read = stand_in
        .seam
        .read_repository(&repository, &["fix/one"], within());
    assert_eq!(
        read.submissions,
        stand_in.read(&["fix/one"]),
        "the submissions read-submission gives"
    );
    assert_eq!(
        read.copies,
        stand_in.seam.copies(&repository),
        "the copies copies gives"
    );
    let asked = stand_in.asked();
    assert_eq!(
        asked[..3],
        [
            "overview --json",
            "status main --all --json",
            "status train/x --all --json",
        ],
        "one overview, then each base's records: {asked:?}"
    );
    let alone = StandIn::new(&[("overview.json", "overview-copies.json")]);
    let read = alone
        .seam
        .read_repository(&alone.repository.dir.to_string_lossy(), &[], within());
    assert_eq!(read.submissions, vec![], "no branch asked");
    assert!(
        matches!(&read.copies, CopiesRead::Read { copies } if copies.len() == 1),
        "the copies: {:?}",
        read.copies
    );
    assert_eq!(alone.asked(), vec!["overview --json".to_string()]);
}

#[test]
fn a_refused_outcome_is_held_with_its_notice_and_owed_until_confirmed() {
    // A landing the forge refused is held with sluice's notice
    // (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    // The inbox collects with no --confirm, and each outcome stays owed
    // under its key until flume confirms it once it has acted on it
    // (flume-confirms-an-outcome-only-once-it-acted-on-it), by one
    // `confirm` ask on sluice host's socket: the stand-in `sluice` answers
    // no confirm, so one run as a command would leave it unconfirmed
    // (residents-ask-each-other-by-socket).
    let stand_in = StandIn::new(&[
        ("inbox.json", "inbox-refused.json"),
        ("confirm.json", "confirm.json"),
    ]);
    let notice = format!(
        "[sluice] #7's landing on main was refused by the forge and is held: {FORGE}. \
         Withdraw it or submit again from its place, or the operator pushes it again once \
         the forge takes it."
    );
    assert_eq!(
        stand_in.seam.inbox(&stand_in.place),
        Inbox::Outcomes {
            outcomes: vec![
                Owed {
                    submission: "6".into(),
                    outcome: landed(),
                    key: Some("6:landed".into()),
                },
                Owed {
                    submission: "7".into(),
                    outcome: SubmissionOutcome::Held { words: notice },
                    key: Some("7:refused".into()),
                },
            ],
            passed_over: vec![],
        }
    );
    assert_eq!(
        stand_in.asked(),
        vec!["inbox --json"],
        "collected with no --confirm, confirming nothing"
    );
    assert_eq!(
        stand_in.seam.confirm(&stand_in.place, "7:refused"),
        Confirmed::Confirmed
    );
    assert_eq!(
        stand_in.asked(),
        vec!["inbox --json", "confirm 7:refused --json"],
        "confirmed by its key once asked"
    );
}

#[test]
fn an_outcome_in_a_state_flume_does_not_read_is_left_owed_and_named() {
    // An outcome in a state flume does not read is left owed and named
    // among the branches passed over, and nothing is confirmed.
    let stand_in = StandIn::new(&[("inbox.json", "inbox-parked.json")]);
    assert_eq!(
        stand_in.seam.inbox(&stand_in.place),
        Inbox::Outcomes {
            outcomes: vec![Owed {
                submission: "6".into(),
                outcome: landed(),
                key: Some("6:landed".into()),
            }],
            passed_over: vec![PassedOver {
                branch: "main".into(),
                words: "#8: sluice gave an outcome in the state \"parked\"".into(),
            }],
        }
    );
    assert_eq!(
        stand_in.asked(),
        vec!["inbox --json"],
        "8:parked left owed, nothing confirmed"
    );
}

#[test]
fn a_refused_record_is_held_with_its_refused_words() {
    // A refused record is read held with the words its record gives,
    // through no wait.
    let stand_in = StandIn::new(&[
        ("overview.json", "overview.json"),
        ("status-main.json", "status-main-refused-words.json"),
        ("status-train-x.json", "status-train-x.json"),
    ]);
    let read = stand_in.read(&["fix/one"]);
    assert_eq!(
        read,
        vec![ReadAcross {
            read: held("7", "fix/one", FORGE, FIX_HEAD),
            passed_over: vec![],
        }]
    );
    assert!(
        !stand_in.waited(),
        "read through a wait: {:?}",
        stand_in.asked()
    );
}

#[test]
fn a_refused_record_without_them_is_held_saying_sluices_record_gives_none() {
    // A refused record without its words: the place's and the base
    // place's, by `from.head`, each read held with words saying sluice's
    // record gives none, neither unread nor passed over.
    let stand_in = StandIn::new(&[
        ("overview.json", "overview.json"),
        ("status-main.json", "status-main.json"),
        ("status-train-x.json", "status-train-x.json"),
    ]);
    assert_eq!(
        stand_in.read(&["fix/one", "train/x"]),
        vec![
            ReadAcross {
                read: held("7", "fix/one", HELD_UNSAID, FIX_HEAD),
                passed_over: vec![],
            },
            ReadAcross {
                read: held("9", "train/x", HELD_UNSAID, TRAIN_HEAD),
                passed_over: vec![],
            },
        ]
    );
    assert!(
        HELD_UNSAID.contains("gives none"),
        "the words say sluice's record gives none: {HELD_UNSAID}"
    );
    assert!(
        !stand_in.waited(),
        "read through a wait: {:?}",
        stand_in.asked()
    );
}

#[test]
fn a_bases_records_are_asked_again_only_once_their_version_moved() {
    // Records are kept until their version moves: each read asks sluice
    // host the overview, and the status of a base only where its records'
    // version moved since the records kept were read
    // (flume-reads-sluices-records-on-sluice-hosts-socket).
    let stand_in = StandIn::new(&[
        ("overview.json", "overview.json"),
        ("status-main.json", "status-main.json"),
        ("status-train-x.json", "status-train-x.json"),
    ]);
    let first = stand_in.read(&["fix/one"]);
    assert_eq!(stand_in.read(&["fix/one"]), first, "the same records");
    let statuses = |asked: &[String]| {
        asked
            .iter()
            .filter(|asked| asked.starts_with("status "))
            .count()
    };
    assert_eq!(
        stand_in.asked(),
        vec![
            "overview --json",
            "status main --all --json",
            "status train/x --all --json",
            "overview --json",
        ],
        "the second read asked no status"
    );
    let given = stand_in
        .log
        .parent()
        .expect("the stand-in's folder")
        .join("answers");
    let overview = fs::read_to_string(given.join("overview.json")).expect("the overview");
    fs::write(
        given.join("overview.json"),
        overview.replacen("\"version\": 41", "\"version\": 42", 1),
    )
    .expect("main's records moved");
    assert_eq!(stand_in.read(&["fix/one"]), first);
    let asked = stand_in.asked();
    assert_eq!(
        statuses(&asked),
        3,
        "main asked again, train/x not: {asked:?}"
    );
    assert_eq!(
        asked.last().map(String::as_str),
        Some("status main --all --json")
    );
}

#[test]
fn a_take_submits_the_base_by_name_and_is_read_from_the_branchs_records() {
    // sluice takes a base into a base place's branch by name: take asks
    // sluice host one `submit` naming the repository as its folder,
    // train/x, main as its head, local, no_wait and json, as the command
    // `submit train/x --head main --drive local --no-wait --json` in the
    // repository would, and runs no sluice command for it, so the process
    // that asks is flume host's (a-worktree-names-its-one-submitter); it is
    // answered as any submit, main its branch and train/x its target;
    // read-taken reads train/x's records alone, the newest entry whose
    // `from.head` is main, a change's landing on train/x newer than an
    // earlier take passed over; no inbox runs for it, and read-submission
    // of train/x gives none of the take
    // (a-submission-by-name-is-the-branchs-own-work).
    let stand_in = StandIn::new(&[
        ("submit.json", "submit-take.json"),
        ("overview.json", "overview.json"),
        ("status-main.json", "status-main.json"),
        ("status-train-x.json", "status-train-x-taken.json"),
    ]);
    let repository = stand_in.repository.dir.to_string_lossy().into_owned();
    let bolt = PlaceRef {
        repository: repository.clone(),
        location: stand_in
            .repository
            .scratch
            .path("places/train--x")
            .to_string_lossy()
            .into_owned(),
        branch: "train/x".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    let revision = Revision::new("c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00");
    assert_eq!(
        stand_in.seam.take(&bolt, &revision, 0),
        Submitted::Submitted {
            submission: Submission {
                id: "12".into(),
                branch: "main".into(),
                target: "train/x".into(),
                state: SubmissionState::Waiting,
                request: None,
                head: Some(revision.clone()),
                priority: Some(0),
                branch_hold: None,
            }
        }
    );
    assert_eq!(
        stand_in
            .seam
            .read_taken(&repository, "train/x", "main")
            .read,
        SubmissionRead::Found {
            submission: Submission {
                id: "12".into(),
                branch: "main".into(),
                target: "train/x".into(),
                state: SubmissionState::Landed {
                    commit: Revision::new("e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1"),
                },
                request: None,
                head: Some(revision.clone()),
                priority: Some(0),
                branch_hold: None,
            }
        }
    );
    let asked = stand_in.asked();
    let submit: serde_json::Value =
        serde_json::from_str(asked.first().map_or("", String::as_str)).expect("the submit asked");
    assert_eq!(
        submit,
        serde_json::json!({
            "ask": "submit",
            "folder": repository,
            "branch": "train/x",
            "head": "main",
            "drive": "local",
            "priority": 0,
            "no_wait": true,
            "json": true,
        }),
        "the submit asked of sluice host"
    );
    assert_eq!(
        asked[1..],
        ["overview --json", "status train/x --all --json"],
        "one read of train/x's records, no sluice command, and no inbox"
    );
    match &stand_in.read(&["train/x"])[0].read {
        SubmissionRead::Found { submission } => assert!(
            submission.id != "12" && submission.branch == "train/x",
            "read-submission of train/x gave the take: {submission:?}"
        ),
        SubmissionRead::None => {}
        other => panic!("read-submission of train/x: {other:?}"),
    }
    assert!(
        !stand_in
            .asked()
            .iter()
            .any(|asked| asked.starts_with("inbox")),
        "an inbox was asked: {:?}",
        stand_in.asked()
    );
}
