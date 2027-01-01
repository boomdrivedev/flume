//! The claims profile over boom reading the answers boom prints: a
//! stand-in `boom` under each test's scratch folder logs each call with
//! the folder it ran in, a line each, and answers from the fixtures under
//! `fixtures/boom/`, whose `README.md` names the code each follows
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).

use crate::common::*;
use flume::profiles::claims::boom::{Boom, Process};
use flume_seams::*;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;

/// Where the fixtures are.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/profiles/fixtures/boom");

/// The help of `boom wait` of a boom that takes no correlation id.
const OLDER_HELP: &str =
    "Usage: boom wait [OPTIONS] [TARGET]\n\nOptions:\n      --origin <ORIGIN>  The origin\n";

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
        fs::write(answers.join("help"), OLDER_HELP).expect("the help");
        fs::write(answers.join("help.code"), "0").expect("the help's exit");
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
  "wait --help") cat "$answers/help"; exit "$(cat "$answers/help.code")" ;;
  "--drive "*" wait --correlation "*" --timeout 0s --json") name=correlated ;;
  "--drive "*" query --json") name=query ;;
  "--drive "*" wait --origin "*" --timeout 0s --json") name=wait ;;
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

    /// The stand-in is a boom that takes a correlation id: its help names
    /// `--correlation`, and a read by an id that holds nothing waits on
    /// nothing.
    fn takes_correlation(&self) {
        fs::write(
            self.answers.join("help"),
            format!("{OLDER_HELP}      --correlation <ID>  The correlation id\n"),
        )
        .expect("the help");
        self.answer_waiting("correlated", "[]");
        self.answer_waiting("wait", "[]");
    }

    /// The stand-in answers `call`, `wait` or `correlated`, with a round that
    /// waits on `versions`, a JSON list.
    fn answer_waiting(&self, call: &str, versions: &str) {
        let answer = format!(
            r#"{{"format": "boom-wait/1", "ended": null, "acts": [], "waiting": {versions}}}"#
        );
        fs::write(self.answers.join(format!("{call}.json")), answer).expect("an answer");
        fs::write(self.answers.join(format!("{call}.code")), "5").expect("its exit");
    }

    /// The repository's folder, as the stand-in's `pwd -P` gives it.
    fn dir(&self) -> PathBuf {
        self.repository.dir.canonicalize().expect("the repository")
    }

    /// The origin that the profile makes of `id` for the repository on the
    /// drive `dev`.
    fn origin(&self, id: &str) -> Result<Option<String>, String> {
        self.seam
            .origin(&self.repository.dir.to_string_lossy(), "dev", id)
    }

    /// Whether the profile says that boom serves the repository on the drive
    /// `dev`.
    fn serves(&self) -> Result<(), String> {
        self.seam
            .serves(&self.repository.dir.to_string_lossy(), "dev")
    }

    /// Whether the profile gives an agent the variable of a correlation id.
    fn gives_the_variable(&self) -> bool {
        !self.seam.variables(ID).is_empty()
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
    let stand_in = StandIn::new("boom 0.38.0");
    stand_in.answer("query", "query-acme.json", 0);
    assert_eq!(stand_in.serves(), Ok(()));
    let dir = stand_in.dir();
    let calls = [
        format!("{} --version", dir.display()),
        format!("{} --drive dev query --json", dir.display()),
    ];
    assert_eq!(
        stand_in.asked(),
        calls,
        "boom's version, then boom query in the repository's folder with the place's drive"
    );

    stand_in.answer("query", "query-refused.json", 2);
    assert_eq!(
        stand_in.serves().expect_err("a repository that boom refuses"),
        "boom query answers for a repository: name it with --repository, or register its remote with boom repo add",
        "boom's words"
    );
    assert_eq!(
        stand_in.asked()[2..],
        calls,
        "the same two calls in the folder that boom refuses"
    );

    let older = StandIn::new("boom 0.29.3");
    older.answer("query", "query-acme.json", 0);
    let reason = older.serves().expect_err("an older boom");
    assert!(
        reason.contains("0.29.3") && reason.contains("0.38.0"),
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
        reason.contains("boom") && reason.contains("0.38.0"),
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
    fs::write(&packaged, "0.40.0\n").expect("boom's package's version");
    assert_eq!(stand_in.serves(), Ok(()));
    assert_eq!(
        stand_in.args(),
        vec!["--drive dev query --json"],
        "boom is asked no --version"
    );

    fs::remove_file(&packaged).expect("boom.version gone");
    let reason = stand_in.serves().expect_err("a boom of no version");
    assert!(
        reason.contains("boom names no version") && reason.contains("0.38.0"),
        "{reason}"
    );
    assert_eq!(
        stand_in.args()[1..],
        ["--version"],
        "boom --version read, and boom queried for nothing"
    );
}

/// The claims-profile spec's "An origin of an id", "No origin" and "A name
/// an elaboration cannot take".
#[test]
fn the_boom_profile_makes_the_origin_of_an_id() {
    let stand_in = StandIn::new("boom 0.38.0");
    stand_in.answer("query", "query-refused.json", 2);
    assert_eq!(stand_in.origin(ID), Ok(None), "a folder boom serves not");
    stand_in.answer("query", "query-refused.json", 3);
    assert!(stand_in.origin(ID).is_err(), "a boom that could not run");
    stand_in.answer("query", "query-acme.json", 0);
    let named = Ok(Some(format!("elaboration:acme/{ID}")));
    assert_eq!(stand_in.origin(ID), named);
    assert_eq!(stand_in.origin(ID), named);
    assert_eq!(
        stand_in.args(),
        ["--drive dev query --json"; 3],
        "asked again until it answers, and once from then"
    );
    let reason = stand_in
        .origin("study--cache_1")
        .expect_err("no elaboration's name");
    assert!(
        reason.contains("study--cache_1")
            && reason.contains("lowercase letters, digits and hyphens"),
        "{reason}"
    );
    assert_eq!(stand_in.args().len(), 3, "such a name runs no boom");
}

/// The claims-profile spec's "The variable"
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
#[test]
fn the_boom_profile_gives_the_variable_of_an_id() {
    let mut stand_in = StandIn::new("boom 0.53.0");
    stand_in.takes_correlation();
    let given = BTreeMap::from([("BOOM_CORRELATION".to_string(), "elb-1".to_string())]);
    assert_eq!(stand_in.seam.variables("elb-1"), given);
    stand_in.seam = stand_in
        .seam
        .with_env("BOOM_CORRELATION", Some("the-callers"));
    read(&stand_in, "wait-waiting.json", 5);
    let ran = fs::read_to_string(stand_in.log.with_extension("correlation")).expect("the runs");
    assert!(
        ran.lines().count() > 1 && ran.lines().all(|given| given == "none"),
        "boom ran with the variable: {ran}"
    );
}

/// The stand-in's `wait` answered with `fixture` exiting `code`, read
/// once on `elaboration:acme/study--cache` on the drive `dev`.
fn read(stand_in: &StandIn, fixture: &str, code: i32) -> RoundRead {
    stand_in.answer("wait", fixture, code);
    stand_in
        .seam
        .round("elaboration:acme/study--cache", None, "dev")
}

/// The claims-profile spec's "The entry of a version".
#[test]
fn the_boom_profile_reads_the_entry_that_proposed_a_version() {
    let stand_in = StandIn::new("boom 0.38.0");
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
    let stand_in = StandIn::new("boom 0.51.0");
    let withdraw = || {
        stand_in
            .seam
            .withdraw("a@1", "dev", "The chore cache was dropped.")
    };
    let show = "--drive dev show --json -- a@1";
    let asked = "--drive dev withdraw --reason=The chore cache was dropped. --provenance=place study--cache, session 7 --json -- a@1";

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

/// The claims-profile spec's "A version with a note".
#[test]
fn the_boom_profile_reads_whether_a_person_noted_a_version() {
    let stand_in = StandIn::new("boom 0.51.0");
    // `show-accepted.json` has no field of notes, as an answer that says
    // nothing of them.
    for (fixture, noted) in [
        ("show-version.json", false),
        ("show-noted.json", true),
        ("show-accepted.json", true),
    ] {
        stand_in.answer("show", fixture, 0);
        assert_eq!(stand_in.seam.noted("a@1", "dev"), Ok(noted), "{fixture}");
    }
    assert_eq!(
        stand_in.args().last().map(String::as_str),
        Some("--drive dev show --json -- a@1")
    );
    stand_in.answer("show", "wait-not-run.json", 3);
    let why = stand_in.seam.noted("a@1", "dev").expect_err("no read");
    assert!(why.contains("no store at"), "{why}");
}

/// The claims-profile spec's "Accepted", "Sent back with notes", "Dropped
/// by a withdrawal", "Still waiting", "The round on one version" and "Boom could not run".
#[test]
fn the_boom_profile_reads_boom_waits_answer() {
    let stand_in = StandIn::new("boom 0.38.0");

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
        vec!["--drive dev wait --origin elaboration:acme/study--cache --timeout 0s --json"],
        "--origin, --timeout 0s, --json and --drive with the place's drive"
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
    match none.round("elaboration:acme/study--cache", None, "dev") {
        RoundRead::CouldNotRead { reason } => assert!(reason.contains("boom"), "{reason}"),
        read => panic!("a read with no boom read {read:?}"),
    }
}

/// The correlation id of the place `study--cache`.
const ID: &str = "8582483ba23ccfa3592caa6cab768bee";

const BY_ID: &str =
    "--drive dev wait --correlation 8582483ba23ccfa3592caa6cab768bee --timeout 0s --json";
const BY_ORIGIN: &str =
    "--drive dev wait --origin elaboration:acme/study--cache --timeout 0s --json";

/// The round of the place `study--cache`, read once by its id and its origin.
fn read_place(stand_in: &StandIn) -> RoundRead {
    stand_in
        .seam
        .round("elaboration:acme/study--cache", Some(ID), "dev")
}

/// The end of a round and the entries of its acts.
fn ended(read: RoundRead) -> (RoundEnd, Vec<u64>) {
    match read {
        RoundRead::Ended { end, acts } => (end, acts.iter().map(|act| act.entry).collect()),
        read => panic!("no round ended: {read:?}"),
    }
}

/// The claims-profile spec's "A boom that takes a correlation id".
#[test]
fn the_boom_profile_finds_a_round_by_its_places_correlation_id() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.takes_correlation();
    stand_in.answer("correlated", "wait-accepted.json", 0);
    assert!(stand_in.gives_the_variable());
    assert_eq!(ended(read_place(&stand_in)), (RoundEnd::Accepted, vec![12]));
    assert_eq!(ended(read_place(&stand_in)), (RoundEnd::Accepted, vec![12]));
    assert_eq!(
        stand_in.args(),
        ["wait --help", BY_ID, BY_ORIGIN, BY_ID, BY_ORIGIN],
        "the help once, and each round by the id and by the origin"
    );
}

/// The claims-profile spec's "An older boom's round".
#[test]
fn the_boom_profile_asks_an_older_boom_by_the_origin_alone() {
    let stand_in = StandIn::new("boom 0.48.1");
    stand_in.answer("wait", "wait-accepted.json", 0);
    assert!(!stand_in.gives_the_variable());
    assert_eq!(ended(read_place(&stand_in)), (RoundEnd::Accepted, vec![12]));
    assert_eq!(stand_in.args(), ["wait --help", BY_ORIGIN]);
    // An id that makes no origin names nothing in an older boom.
    assert_eq!(
        stand_in.seam.round(ID, Some(ID), "dev"),
        RoundRead::Waiting { versions: vec![] }
    );
    assert_eq!(stand_in.args().len(), 2, "and boom is asked nothing of it");
}

/// The claims-profile spec's "A place that began under an older boom".
#[test]
fn the_boom_profile_finds_the_round_of_a_place_that_began_under_an_older_boom() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.takes_correlation();
    stand_in.answer("wait", "wait-accepted.json", 0);
    assert_eq!(ended(read_place(&stand_in)), (RoundEnd::Accepted, vec![12]));

    // A version of either keeps the round open.
    stand_in.answer_waiting("correlated", r#"["b@1"]"#);
    let waiting = |versions: &[&str]| RoundRead::Waiting {
        versions: versions.iter().map(|version| version.to_string()).collect(),
    };
    assert_eq!(read_place(&stand_in), waiting(&["b@1"]));
    stand_in.answer_waiting("wait", r#"["a@1"]"#);
    assert_eq!(read_place(&stand_in), waiting(&["b@1", "a@1"]));

    // Both ended: the version of the send back in entry 14 was proposed in
    // entry 3711, so the accept in entry 12 ended a round before it.
    stand_in.answer("wait", "wait-accepted.json", 0);
    stand_in.answer("correlated", "wait-sent-back.json", 3);
    stand_in.answer("show", "show-version.json", 0);
    assert_eq!(ended(read_place(&stand_in)), (RoundEnd::SentBack, vec![14]));
    // Proposed in entry 11, it waited as the accept came: one round.
    let shown = fs::read_to_string(stand_in.answers.join("show.json")).expect("the version");
    assert!(shown.contains("3711"), "{shown}");
    fs::write(
        stand_in.answers.join("show.json"),
        shown.replace("3711", "11"),
    )
    .expect("the version");
    assert_eq!(
        ended(read_place(&stand_in)),
        (RoundEnd::SentBack, vec![12, 14])
    );
}

/// The claims-profile spec's "A boom that cannot be asked".
#[test]
fn the_boom_profile_reads_no_round_of_a_boom_that_cannot_be_asked() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.takes_correlation();
    let code = stand_in.answers.join("help.code");
    fs::write(&code, "1").expect("the help's exit");
    assert!(!stand_in.gives_the_variable());
    assert!(
        matches!(read_place(&stand_in), RoundRead::CouldNotRead { reason } if reason.contains("boom wait --help"))
    );
    fs::write(&code, "0").expect("the help's exit");
    assert!(stand_in.gives_the_variable(), "it is asked again");
}

/// The claims-profile spec's "A boom that stays silent".
#[test]
fn the_boom_profile_ends_a_boom_that_stays_silent() {
    let stand_in = StandIn::new("boom 0.53.0");
    let program = stand_in.folder.join("bin/boom");
    fs::write(&program, "#!/bin/sh\nsleep 600\n").expect("a silent boom");
    let bound = std::time::Duration::from_secs(1);
    let seam = stand_in.seam.clone().with_runs(Arc::new(Process { bound }));
    let asked = std::time::Instant::now();
    let read = seam.sends("d1", 0);
    assert!(asked.elapsed() < std::time::Duration::from_secs(60));
    let said = "boom did not answer within 1 s, and flume ended it";
    assert!(
        matches!(&read, SendsRead::CouldNotRead { reason } if reason.contains(said)),
        "{read:?}"
    );
}

/// The claims-profile spec's "A note on a version of a correlation id".
#[test]
fn the_boom_profile_gives_a_notes_correlation_id_where_it_has_no_elaboration() {
    let stand_in = StandIn::new("boom 0.53.0");
    stand_in.answer("sends", "sends-two.json", 0);
    let path = stand_in.answers.join("sends.json");
    let sent = fs::read_to_string(&path).expect("the sends");
    let without = r#""elaboration": null"#;
    assert!(sent.contains(without), "{sent}");
    fs::write(
        &path,
        sent.replace(without, &format!(r#"{without}, "correlation": "{ID}""#)),
    )
    .expect("the sends");
    let SendsRead::Read { sends, .. } = stand_in.seam.sends("dev", 3700) else {
        panic!("the sends were not read");
    };
    let origins: Vec<_> = sends[0].notes.iter().map(|note| &note.origin).collect();
    assert_eq!(
        origins,
        [
            &Some("elaboration:acme/study--cache".to_string()),
            &Some(ID.to_string())
        ]
    );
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
    let stand_in = StandIn::new("boom 0.38.0");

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
                        origin: Some("elaboration:acme/study--cache".into()),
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
    let stand_in = StandIn::new("boom 0.51.0");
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
    let older = StandIn::new("boom 0.38.0");
    let IntentRead::CouldNotRead { reason } = older.seam.intent("checkout-is-quick", "dev") else {
        panic!("an older boom read an intent");
    };
    assert!(
        reason.contains("answers no --drive dev intents"),
        "{reason}"
    );
}
