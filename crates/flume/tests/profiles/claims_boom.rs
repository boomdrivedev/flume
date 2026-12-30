//! The claims profile over boom reading the answers boom prints: a
//! stand-in `boom` under each test's scratch folder logs each call with
//! the folder it ran in, a line each, and answers from the fixtures under
//! `fixtures/boom/`, whose `README.md` names the code each follows
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).

use crate::common::*;
use flume::profiles::claims::boom::Boom;
use flume_seams::*;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Where the fixtures are.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/profiles/fixtures/boom");

/// A scratch repository, and the profile over a stand-in `boom` that
/// answers from the fixtures it was given.
struct StandIn {
    repository: Repository,
    folder: PathBuf,
    answers: PathBuf,
    log: PathBuf,
    seam: Boom,
}

impl StandIn {
    /// The stand-in naming `version` at `boom --version`, and answering
    /// `query`, `wait`, `sends`, `intents` and `intent` as
    /// [`StandIn::answer`] gives them; any other call it refuses in boom's
    /// refusal.
    fn new(version: &str) -> StandIn {
        let repository = Repository::new("boom-claims");
        let folder = repository.scratch.path("stand-in");
        let (bin, answers) = (folder.join("bin"), folder.join("answers"));
        for dir in [&bin, &answers] {
            fs::create_dir_all(dir).expect("the stand-in's folders");
        }
        fs::write(answers.join("version"), format!("{version}\n")).expect("the version");
        let log = folder.join("asked");
        let program = bin.join("boom");
        fs::write(
            &program,
            format!(
                r#"#!/bin/sh
printf '%s %s\n' "$(pwd -P)" "$*" >>'{log}'
printf '%s\n' "${{BOOM_CORRELATION-none}}" >>'{log}.correlation'
answers='{answers}'
case "$*" in
  "--version") cat "$answers/version"; exit 0 ;;
  "--drive "*" query --json") name=query ;;
  "--drive "*" wait --correlation "*" --timeout 0s --json") name=wait ;;
  "--drive "*" wait --timeout 0s --json -- "*) name=wait ;;
  "--drive "*" sends --after "*" --json") name=sends ;;
  "--drive "*" withdraw --reason="*" --provenance="*" --json -- "*) name=withdraw ;;
  "--drive "*" intents --json") name=intents ;;
  "--drive "*" intent show --json -- "*) name=intent ;;
  "--drive "*" show --json -- "*) name=show ;;
  *) name= ;;
esac
if [ -n "$name" ] && [ -f "$answers/$name.json" ]; then
  cat "$answers/$name.json"
  exit "$(cat "$answers/$name.code")"
fi
printf '{{"format": "boom-refused/1", "refused": {{"reason": "the stand-in answers no %s"}}}}\n' "$*"
exit 2
"#,
                log = log.display(),
                answers = answers.display(),
            ),
        )
        .expect("the stand-in");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it runs");
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH");
        let seam = Boom::new().with_env("PATH", Some(&path.to_string_lossy()));
        StandIn {
            repository,
            folder,
            answers,
            log,
            seam,
        }
    }

    /// The stand-in answers `call`, `query`, `wait`, `sends`, `intents` or
    /// `intent`, with `fixture`, exiting `code`.
    fn answer(&self, call: &str, fixture: &str, code: i32) {
        fs::copy(
            format!("{FIXTURES}/{fixture}"),
            self.answers.join(format!("{call}.json")),
        )
        .expect("a fixture");
        fs::write(self.answers.join(format!("{call}.code")), code.to_string()).expect("its exit");
    }

    /// The repository's folder, as the stand-in's `pwd -P` gives it.
    fn dir(&self) -> PathBuf {
        self.repository.dir.canonicalize().expect("the repository")
    }

    /// Whether the profile says that boom serves the repository on the drive
    /// `dev`.
    fn serves(&self) -> Result<(), String> {
        self.seam
            .serves(&self.repository.dir.to_string_lossy(), "dev")
    }

    /// Each call the stand-in was asked, in order, as `<folder> <args>`.
    fn asked(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// Each call's arguments, its folder left out.
    fn args(&self) -> Vec<String> {
        self.asked()
            .iter()
            .map(|asked| {
                asked
                    .split_once(' ')
                    .map_or("", |(_, args)| args)
                    .to_string()
            })
            .collect()
    }
}

/// The claims-profile spec's "Served, and not", "An older boom" and "The
/// kinds".
#[test]
fn the_boom_profile_says_whether_boom_serves_a_repository() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.answer("query", "query-acme.json", 0);
    assert_eq!(stand_in.serves(), Ok(()));
    let dir = stand_in.dir();
    assert_eq!(
        stand_in.asked(),
        vec![
            format!("{} --version", dir.display()),
            format!("{} --drive dev query --json", dir.display()),
        ],
        "boom's version, then boom query in the repository's folder on the place's drive"
    );

    stand_in.answer("query", "query-refused.json", 2);
    assert_eq!(
        stand_in.serves().expect_err("a repository that boom refuses"),
        "boom query answers for a repository: name it with --repository, or register its remote with boom repo add",
        "boom's words"
    );

    assert_eq!(
        stand_in.asked()[2..],
        [
            format!("{} --version", dir.display()),
            format!("{} --drive dev query --json", dir.display()),
        ],
        "the same two calls in the folder that boom refuses"
    );

    let older = StandIn::new("boom 0.29.3");
    older.answer("query", "query-acme.json", 0);
    let reason = older.serves().expect_err("an older boom");
    assert!(
        reason.contains("0.29.3") && reason.contains("0.53.0"),
        "{reason}"
    );
    assert_eq!(
        older.args(),
        vec!["--version"],
        "an older boom is queried for nothing"
    );

    let none = Boom::new().with_env(
        "PATH",
        Some(&stand_in.folder.join("nowhere").to_string_lossy()),
    );
    let reason = none
        .serves(&stand_in.repository.dir.to_string_lossy(), "dev")
        .expect_err("no boom");
    assert!(
        reason.contains("boom") && reason.contains("0.53.0"),
        "{reason}"
    );

    assert_eq!(
        stand_in.seam.kinds(),
        vec![
            "invariant",
            "decision",
            "assumption",
            "term",
            "context",
            "narrative",
            "outline"
        ]
    );
}

/// The claims-profile spec's "A boom whose package names its version" and
/// "A boom of no version": a boom whose `--version` names its revision is
/// read by the `boom.version` beside it, and asked no `--version`; with
/// none beside it, it names no version
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[test]
fn the_boom_profile_reads_booms_version_from_its_package() {
    let stand_in = StandIn::new(
        "boom revision 0123456789abcdef0123456789abcdef01234567, built by rustc 1.91.0 for aarch64-apple-darwin",
    );
    stand_in.answer("query", "query-acme.json", 0);
    let packaged = stand_in.folder.join("bin/boom.version");
    fs::write(&packaged, "0.54.0\n").expect("boom's package's version");
    assert_eq!(stand_in.serves(), Ok(()));
    assert_eq!(
        stand_in.args(),
        vec!["--drive dev query --json"],
        "boom is asked no --version"
    );

    fs::remove_file(&packaged).expect("boom.version gone");
    let reason = stand_in.serves().expect_err("a boom of no version");
    assert!(
        reason.contains("boom names no version") && reason.contains("0.53.0"),
        "{reason}"
    );
    assert_eq!(
        stand_in.args()[1..],
        ["--version"],
        "boom --version read, and boom queried for nothing"
    );
}

/// The claims-profile spec's "The variable"
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
#[test]
fn the_boom_profile_gives_the_variable_of_an_id() {
    let mut stand_in = StandIn::new("boom 0.53.0");
    let given = BTreeMap::from([("BOOM_CORRELATION".to_string(), "elb-1".to_string())]);
    assert_eq!(stand_in.seam.variables("elb-1"), given);
    stand_in.seam = stand_in
        .seam
        .with_env("BOOM_CORRELATION", Some("the-callers"));
    read(&stand_in, "wait-waiting.json", 5);
    let ran = fs::read_to_string(stand_in.log.with_extension("correlation"));
    assert_eq!(
        ran.ok().as_deref(),
        Some("none\n"),
        "boom ran with no variable"
    );
}

/// The stand-in's `wait` answered with `fixture` exiting `code`, read
/// once on `elb-1` on the drive `dev`.
fn read(stand_in: &StandIn, fixture: &str, code: i32) -> RoundRead {
    stand_in.answer("wait", fixture, code);
    stand_in.seam.round("elb-1", "dev")
}

/// The claims-profile spec's "The entry of a version".
#[test]
fn the_boom_profile_reads_the_entry_that_proposed_a_version() {
    let stand_in = StandIn::new("boom 0.53.0");
    let why = stand_in
        .seam
        .proposed_in("a@1", "dev")
        .expect_err("a refusal gives no entry");
    assert!(why.contains("the stand-in answers no"), "{why}");
    stand_in.answer("show", "show-version.json", 0);
    assert_eq!(stand_in.seam.proposed_in("a@1", "dev"), Ok(3711));
    assert_eq!(
        stand_in.args().last().map(String::as_str),
        Some("--drive dev show --json -- a@1")
    );
}

/// The claims-profile spec's "A version withdrawn", "A version that is
/// answered, or a person's" and "A withdrawal that boom refuses".
#[test]
fn the_boom_profile_withdraws_a_version_in_the_name_that_proposed_it() {
    let stand_in = StandIn::new("boom 0.53.0");
    let withdraw = || {
        stand_in
            .seam
            .withdraw("a@1", "dev", "its place was dropped")
    };
    let show = "--drive dev show --json -- a@1";
    let asked = "--drive dev withdraw --reason=its place was dropped --provenance=place study--cache, session 7 --json -- a@1";

    stand_in.answer("show", "show-version.json", 0);
    stand_in.answer("withdraw", "withdrawn.json", 0);
    assert_eq!(withdraw(), VersionWithdrawal::Withdrawn);
    assert_eq!(stand_in.args(), [show, asked]);

    stand_in.answer("withdraw", "query-refused.json", 2);
    let VersionWithdrawal::CouldNot { reason } = withdraw() else {
        panic!("a refused withdrawal of a version that waits");
    };
    assert!(reason.contains("boom query answers"), "{reason}");
    assert_eq!(
        stand_in.args()[2..],
        [show, asked, show],
        "read once more after the refusal"
    );

    for (fixture, left) in [
        ("show-accepted.json", VersionWithdrawal::Closed),
        ("show-persons.json", VersionWithdrawal::APersons),
    ] {
        stand_in.answer("show", fixture, 0);
        assert_eq!(withdraw(), left, "{fixture}");
        assert_eq!(
            stand_in.args().last().map(String::as_str),
            Some(show),
            "{fixture}: boom was asked a withdrawal"
        );
    }

    stand_in.answer("show", "wait-not-run.json", 3);
    assert!(
        matches!(withdraw(), VersionWithdrawal::CouldNot { reason } if reason.contains("no store at")),
        "a boom that cannot run"
    );
}

/// The claims-profile spec's "Accepted", "Sent back with notes", "Dropped
/// by a withdrawal", "Still waiting", "The round on one version" and "Boom could not run".
#[test]
fn the_boom_profile_reads_boom_waits_answer() {
    let stand_in = StandIn::new("boom 0.53.0");

    assert_eq!(
        read(&stand_in, "wait-accepted.json", 0),
        RoundRead::Ended {
            end: RoundEnd::Accepted,
            acts: vec![RoundAct {
                act: "accepted".into(),
                entry: 12,
                person: Some("ada".into()),
                at: 1_796_637_600,
                reason: None,
                versions: vec!["cache-is-read-once@1a2b3c4d5e6f".into()],
                notes: vec![],
            }],
        }
    );
    assert_eq!(
        stand_in.args(),
        vec!["--drive dev wait --correlation elb-1 --timeout 0s --json"],
        "--correlation, --timeout 0s, --json and --drive with the place's drive"
    );

    let RoundRead::Ended {
        end: RoundEnd::SentBack,
        acts,
    } = read(&stand_in, "wait-sent-back.json", 3)
    else {
        panic!("a send back read otherwise");
    };
    assert_eq!(acts.len(), 1);
    assert_eq!(
        (
            acts[0].act.as_str(),
            acts[0].person.as_deref(),
            acts[0].entry
        ),
        ("sent_back", Some("ada"), 14)
    );
    assert_eq!(
        acts[0].notes,
        vec![
            RoundNote {
                name: "the-cache-2-say-why".into(),
                claim: "the-cache".into(),
                version: "0a1b2c3d4e5f".into(),
                paragraph: 2,
                words: "say why the cache is read once".into(),
                selected: None,
            },
            RoundNote {
                name: "the-cache-3-a-drive".into(),
                claim: "the-cache".into(),
                version: "0a1b2c3d4e5f".into(),
                paragraph: 3,
                words: "say what a drive is".into(),
                selected: Some(SelectedWords {
                    words: "a drive".into(),
                    before: "each place names ".into(),
                    after: " when it is made".into(),
                }),
            },
        ]
    );

    let RoundRead::Ended {
        end: RoundEnd::Dropped,
        acts,
    } = read(&stand_in, "wait-withdrawn.json", 4)
    else {
        panic!("a withdrawal read otherwise");
    };
    assert_eq!(
        (
            acts[0].act.as_str(),
            acts[0].person.as_deref(),
            acts[0].reason.as_deref()
        ),
        ("withdrawn", None, Some("folded into b"))
    );

    assert_eq!(
        read(&stand_in, "wait-waiting.json", 5),
        RoundRead::Waiting {
            versions: vec!["a@1".into()]
        }
    );

    // The round on one version is asked for by the version, and read the same.
    stand_in.answer("wait", "wait-waiting.json", 5);
    assert_eq!(
        stand_in.seam.round_on("a@1", "dev"),
        RoundRead::Waiting {
            versions: vec!["a@1".into()]
        }
    );
    assert_eq!(
        stand_in.args().last().map(String::as_str),
        Some("--drive dev wait --timeout 0s --json -- a@1")
    );

    assert_eq!(
        read(&stand_in, "wait-not-run.json", 3),
        RoundRead::CouldNotRead {
            reason: "no store at /home/ada/.local/share/boom/drives/local: boom init makes one"
                .into()
        },
        "a boom-not-run/1 on exit 3 is no send back"
    );
    let none = Boom::new().with_env(
        "PATH",
        Some(&stand_in.folder.join("nowhere").to_string_lossy()),
    );
    match none.round("elb-1", "dev") {
        RoundRead::CouldNotRead { reason } => assert!(reason.contains("boom"), "{reason}"),
        read => panic!("a read with no boom read {read:?}"),
    }
}

/// The stand-in's `sends` answered with `fixture` exiting `code`, read
/// once after `after` on the drive `dev`.
fn sends(stand_in: &StandIn, fixture: &str, code: i32, after: u64) -> SendsRead {
    stand_in.answer("sends", fixture, code);
    stand_in.seam.sends("dev", after)
}

/// The claims-profile spec's "A send of two notes", "No send after the
/// position" and "Boom refuses the position".
#[test]
fn the_boom_profile_reads_boom_sends_answer() {
    let stand_in = StandIn::new("boom 0.53.0");

    assert_eq!(
        sends(&stand_in, "sends-two.json", 0, 3700),
        SendsRead::Read {
            last: 3720,
            sends: vec![NotesSent {
                entry: 3712,
                person: "ada".into(),
                at: 1_796_641_200,
                notes: vec![
                    SentNote {
                        name: "a-2-say-why".into(),
                        claim: "a".into(),
                        version: "1".into(),
                        paragraph: 2,
                        words: "say why the cache is read once".into(),
                        person: "ada".into(),
                        selected: None,
                        origin: Some("elb-1".into()),
                    },
                    SentNote {
                        name: "b-3-a-drive".into(),
                        claim: "b".into(),
                        version: "1".into(),
                        paragraph: 3,
                        words: "say what a drive is".into(),
                        person: "ada".into(),
                        selected: Some(SelectedWords {
                            words: "a drive".into(),
                            before: "each place names ".into(),
                            after: " when it is made".into(),
                        }),
                        origin: None,
                    },
                ],
            }],
        }
    );
    assert_eq!(
        stand_in.args(),
        vec!["--drive dev sends --after 3700 --json"],
        "sends, --after with the position, --json and --drive with the drive"
    );

    assert_eq!(
        sends(&stand_in, "sends-none.json", 0, 3670),
        SendsRead::Read {
            last: 3670,
            sends: vec![]
        }
    );

    assert_eq!(
        sends(&stand_in, "sends-refused.json", 2, 9000),
        SendsRead::CouldNotRead {
            reason: "--after 9000 names an entry after the log: the log ends at entry 3720".into()
        },
        "a position after the log is refused in boom's words"
    );
    assert_eq!(
        sends(&stand_in, "wait-not-run.json", 3, 0),
        SendsRead::CouldNotRead {
            reason: "no store at /home/ada/.local/share/boom/drives/local: boom init makes one"
                .into()
        },
        "a boom-not-run/1 is a read that could not run"
    );
    assert!(
        matches!(
            sends(&stand_in, "sends-two.json", 2, 0),
            SendsRead::CouldNotRead { .. }
        ),
        "a boom-sends/1 on an exit other than 0 is no read"
    );
    let none = Boom::new().with_env(
        "PATH",
        Some(&stand_in.folder.join("nowhere").to_string_lossy()),
    );
    match none.sends("dev", 0) {
        SendsRead::CouldNotRead { reason } => assert!(reason.contains("boom"), "{reason}"),
        read => panic!("a read with no boom read {read:?}"),
    }
}

/// The claims-profile spec's "An intent with two claims" and "No such
/// intent, and an older boom"
/// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
#[test]
fn the_boom_profile_reads_an_intent() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.answer("intents", "intents-two.json", 0);
    stand_in.answer("intent", "intent-shown.json", 0);
    assert_eq!(
        stand_in.seam.intent("checkout-is-quick", "dev"),
        IntentRead::Read {
            words: Some(IntentWords {
                text: "Checkout takes under a minute.\n\nEach payment is one tap.\n".into(),
                version: "93d0eae827c6".into(),
            }),
            claims: vec!["a-page-is-quick@0a1b2c3d4e5f".into()],
        }
    );
    let shown = [
        "--drive dev intents --json",
        "--drive dev intent show --json -- checkout-is-quick",
    ];
    assert_eq!(stand_in.args(), shown);

    assert_eq!(
        stand_in.seam.intent("nowhere", "dev"),
        IntentRead::Unknown,
        "a name that is not listed"
    );
    assert_eq!(
        stand_in.args(),
        [shown[0], shown[1], shown[0]],
        "a name that is not listed is not shown"
    );

    // A boom of a release before intents knows no such command.
    let older = StandIn::new("boom 0.53.0");
    let IntentRead::CouldNotRead { reason } = older.seam.intent("checkout-is-quick", "dev") else {
        panic!("an older boom read an intent");
    };
    assert!(
        reason.contains("answers no --drive dev intents"),
        "{reason}"
    );
}
