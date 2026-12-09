//! The claims profile over boom reading the answers boom 0.38.0 prints: a
//! stand-in `boom` under each test's scratch folder logs each call with
//! the folder it ran in, a line each, and answers from the fixtures under
//! `fixtures/boom/`, whose `README.md` names the code each follows
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom).

use crate::common::*;
use flume::profiles::claims::boom::Boom;
use flume_seams::*;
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
    /// `query` and `wait` as [`StandIn::answer`] gives them; any other call
    /// it refuses in boom's refusal.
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
answers='{answers}'
case "$*" in
  "--version") cat "$answers/version"; exit 0 ;;
  "--drive "*" query --json") name=query ;;
  "--drive "*" wait --origin "*" --timeout 0s --json") name=wait ;;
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

    /// The stand-in answers `call`, `query` or `wait`, with `fixture`,
    /// exiting `code`.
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

    /// The origin the profile names for `place` on the drive `dev`.
    fn origin(&self, place: &str) -> OriginNamed {
        self.seam
            .origin(&self.repository.dir.to_string_lossy(), "dev", place)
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

/// The reason of a refused origin.
fn refused(named: OriginNamed) -> String {
    match named {
        OriginNamed::Refused { reason } => reason,
        named => panic!("the origin was named: {named:?}"),
    }
}

/// The claims-profile spec's "An origin named", "A repository Boom does
/// not serve", "A name an elaboration cannot take", "An older boom" and
/// "The kinds".
#[test]
fn the_boom_profile_names_an_origin() {
    let stand_in = StandIn::new("boom 0.38.0");
    stand_in.answer("query", "query-acme.json", 0);
    assert_eq!(
        stand_in.origin("study--cache"),
        OriginNamed::Named("elaboration:acme/study--cache".into())
    );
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
        refused(stand_in.origin("study--cache")),
        "boom query answers for a repository: name it with --repository, or register its remote with boom repo add",
        "boom's words"
    );

    let reason = refused(stand_in.origin("study--cache_1"));
    assert!(
        reason.contains("study--cache_1")
            && reason.contains("lowercase letters, digits and hyphens"),
        "{reason}"
    );
    assert_eq!(
        stand_in.args().len(),
        4,
        "a name an elaboration cannot take runs no boom: {:?}",
        stand_in.asked()
    );

    let older = StandIn::new("boom 0.29.3");
    older.answer("query", "query-acme.json", 0);
    let reason = refused(older.origin("study--cache"));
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
    let reason = refused(none.origin(
        &stand_in.repository.dir.to_string_lossy(),
        "dev",
        "study--cache",
    ));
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
