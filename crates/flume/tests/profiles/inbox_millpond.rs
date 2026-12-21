//! The host's inbox's `millpond` profile over a stand-in millpond under
//! each test's scratch folder, which keeps one drive's settings text,
//! answers `status` with a host, logs each call with its arguments and the
//! text of each `--set`, and exits 1 with its words where a test scripts
//! it: the read, the source it writes for a drive's follows, when it
//! records nothing, how it records and refuses, and the inbox seam's
//! scenarios (a-drive-follows-releases-by-one-choice-and-one-yes,
//! a-drives-follows-are-one-source-of-its-settings,
//! one-conformance-suite-holds-every-profile-to-flumes-contracts).

use crate::common::*;
use flume::profiles::inbox::millpond::{MillpondInbox, SOURCE};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::inbox::{self, first, follow, second, InboxHarness, FIRST, SECOND};
use flume_seams::inbox::{Inbox, Kept};
use flume_seams::Follow;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The stand-in's script: `@dir@` its folder. Each call's words go on a
/// line of `calls`; a run whose phase, `read`, `status` or `set`, has a
/// file `refuse-<phase>` says that file's words on its errors, removes
/// it, and exits 1. A read answers `settings.toml` as the recorded text,
/// or none where there is no such file; a status answers the host in
/// `host`; a `--set` keeps the file's text in `sets/<n>.toml` and as the
/// recorded text, and answers it. The texts hold no backslash: sed
/// escapes each `"` for the JSON it answers.
const SCRIPT: &str = r#"#!/bin/sh
dir='@dir@'
printf '%s\n' "$*" >> "$dir/calls"
phase=read
case " $* " in
  *" status "*) phase=status ;;
  *" --set "*) phase=set ;;
esac
if [ -f "$dir/refuse-$phase" ]; then
  cat "$dir/refuse-$phase" >&2
  rm -f "$dir/refuse-$phase"
  exit 1
fi
drive=''
file=''
previous=''
for word in "$@"; do
  case "$previous" in
    --drive) drive="$word" ;;
    --set) file="$word" ;;
  esac
  previous="$word"
done
answer() {
  if [ -f "$dir/settings.toml" ]; then
    printf '{"drive": "%s", "recorded": {"text": "' "$drive"
    sed -e 's/"/\\"/g' "$dir/settings.toml" | awk 'BEGIN { ORS = "" } { print $0 "\\n" }'
    printf '", "host": "deneb", "at": "2026-12-17T00:00:00Z"}}\n'
  else
    printf '{"drive": "%s", "recorded": null}\n' "$drive"
  fi
}
case "$phase" in
  status)
    printf '{"drive": "%s", "host": "%s"}\n' "$drive" "$(cat "$dir/host")"
    ;;
  set)
    n=$(ls "$dir/sets" | wc -l | tr -d ' ')
    cp "$file" "$dir/sets/$n.toml"
    cp "$file" "$dir/settings.toml"
    answer
    ;;
  *)
    answer
    ;;
esac
"#;

/// A stand-in millpond in a scratch folder of its own, and the profile
/// over it, which runs it first on `PATH` and writes its files under the
/// scratch folder's `temp`.
struct Millpond {
    scratch: Scratch,
    dir: PathBuf,
    inbox: MillpondInbox,
}

impl Millpond {
    /// The stand-in, keeping no settings, its status naming `deneb`.
    fn new() -> Millpond {
        let scratch = Scratch::new("inbox-millpond");
        let dir = scratch.path("millpond");
        let bin = scratch.path("bin");
        let temp = scratch.path("temp");
        for folder in [&dir, &bin, &temp, &dir.join("sets")] {
            std::fs::create_dir_all(folder).expect("the stand-in's folders");
        }
        let program = bin.join("millpond");
        std::fs::write(&program, SCRIPT.replace("@dir@", &dir.to_string_lossy()))
            .expect("the stand-in");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("the stand-in made runnable");
        std::fs::write(dir.join("host"), "deneb").expect("the host");
        let path = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let inbox = MillpondInbox::new().on_path(path).with_temp(&temp);
        Millpond {
            scratch,
            dir,
            inbox,
        }
    }

    /// The drive's settings recorded as `text`.
    fn recorded_as(&self, text: &str) {
        std::fs::write(self.dir.join("settings.toml"), text).expect("the settings");
    }

    /// The drive's settings as the stand-in keeps them, none where none
    /// are recorded.
    fn recorded(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("settings.toml")).ok()
    }

    /// The stand-in's status names the host `host`.
    fn host_is(&self, host: &str) {
        std::fs::write(self.dir.join("host"), host).expect("the host");
    }

    /// The next run of `phase`, `read`, `status` or `set`, exits 1 saying
    /// `words`.
    fn refuse(&self, phase: &str, words: &str) {
        std::fs::write(self.dir.join(format!("refuse-{phase}")), words).expect("the refusal");
    }

    /// Each call's words, in order, a `--set`'s file given as `<file>`.
    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("calls"))
            .unwrap_or_default()
            .lines()
            .map(|line| {
                let words: Vec<&str> = line.split(' ').collect();
                words
                    .iter()
                    .enumerate()
                    .map(|(at, word)| {
                        if at > 0 && words[at - 1] == "--set" {
                            "<file>"
                        } else {
                            word
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    /// The calls that recorded settings.
    fn sets(&self) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|call| call.contains("--set"))
            .collect()
    }

    /// The calls that asked the status.
    fn statuses(&self) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|call| call.starts_with("status "))
            .collect()
    }

    /// The text of each `--set`, in order.
    fn set_texts(&self) -> Vec<String> {
        (0..self.sets().len())
            .map(|n| {
                std::fs::read_to_string(self.dir.join("sets").join(format!("{n}.toml")))
                    .expect("a set's text")
            })
            .collect()
    }

    /// The files under the profile's temporary folder.
    fn temp_files(&self) -> usize {
        std::fs::read_dir(self.scratch.path("temp"))
            .expect("the temporary folder")
            .count()
    }

    fn keep(&self, follows: &[Follow]) -> Result<Kept, String> {
        self.inbox.keep_follows("atlas", follows)
    }
}

/// The settings `text` as TOML.
fn read(text: &str) -> toml::Table {
    text.parse()
        .unwrap_or_else(|error| panic!("the settings do not read: {error}\n{text}"))
}

/// The source's entries in `text`, each as its follow, its repository and
/// its packages, in order.
fn entries(text: &str) -> Vec<(String, String, Vec<String>)> {
    let settings = read(text);
    let source = &settings["adapters"][SOURCE.adapter];
    source[SOURCE.config][SOURCE.follows]
        .as_array()
        .expect("the source's follows")
        .iter()
        .map(|entry| {
            (
                entry[SOURCE.follow].as_str().expect("a follow").into(),
                entry[SOURCE.repository]
                    .as_str()
                    .expect("a repository")
                    .into(),
                entry[SOURCE.packages]
                    .as_array()
                    .expect("packages")
                    .iter()
                    .map(|package| package.as_str().expect("a package").into())
                    .collect(),
            )
        })
        .collect()
}

/// The entry of `follow` reading `repository` with its one package.
fn entry(follow: &str, repository: &str) -> (String, String, Vec<String>) {
    (
        follow.into(),
        repository.into(),
        vec![format!("pkg:github/{repository}")],
    )
}

/// Settings a person recorded: a comment, a limit, and headwater's own
/// source with its host and schedule.
const PERSONS: &str = r#"# the drive's settings, kept by hand
limit = 4096

[adapters.headwater]
host = "vega"
schedule = "15 * * * *"

[adapters.headwater.config]
repository = "madswan/web"
"#;

/// inbox-profile's "Settings recorded and none" and "millpond refuses the
/// read".
#[test]
fn the_profile_reads_the_settings_as_millpond_answers_them() {
    let millpond = Millpond::new();
    assert_eq!(millpond.keep(&[first()]), Ok(Kept::Recorded));
    millpond.recorded_as(PERSONS);
    assert_eq!(millpond.keep(&[first()]), Ok(Kept::Recorded));
    let calls = millpond.calls();
    let reads: Vec<usize> = calls
        .iter()
        .enumerate()
        .filter(|(_, call)| *call == "settings --drive atlas --json")
        .map(|(at, _)| at)
        .collect();
    assert_eq!(reads.len(), 2, "{calls:?}");
    assert_eq!(reads[0], 0, "the first keep reads first: {calls:?}");
    assert_eq!(
        calls[reads[1] - 1],
        "settings --drive atlas --set <file> --json",
        "the second keep reads first, after the first's record: {calls:?}"
    );

    let refused = Millpond::new();
    refused.refuse("read", "millpond: the store of atlas is held\n");
    assert_eq!(
        refused.keep(&[first()]),
        Err("the store of atlas is held".to_string())
    );
    assert_eq!(
        refused.sets(),
        Vec::<String>::new(),
        "a set after a refused read"
    );
}

/// inbox-profile's "Two follows, one reading no repository".
#[test]
fn the_source_names_each_repository_of_each_follow() {
    let millpond = Millpond::new();
    let reads_two = follow(
        FIRST,
        &[
            ("madswan/web", &["pkg:github/madswan/web"]),
            ("madswan/api", &["pkg:github/madswan/api"]),
        ],
    );
    let reads_none = follow(SECOND, &[]);
    assert_eq!(millpond.keep(&[reads_two, reads_none]), Ok(Kept::Recorded));
    let texts = millpond.set_texts();
    assert_eq!(texts.len(), 1);
    assert!(
        texts[0].contains(&format!("[adapters.{}]", SOURCE.adapter)),
        "{}",
        texts[0]
    );
    assert_eq!(
        entries(&texts[0]),
        [entry(FIRST, "madswan/web"), entry(FIRST, "madswan/api")]
    );
    assert!(!texts[0].contains(SECOND), "{}", texts[0]);
}

/// inbox-profile's "A source added to a person's settings".
#[test]
fn a_new_source_runs_on_this_host_each_hour() {
    let millpond = Millpond::new();
    millpond.host_is("deneb");
    millpond.recorded_as(PERSONS);
    assert_eq!(millpond.keep(&[first()]), Ok(Kept::Recorded));
    assert_eq!(millpond.statuses(), ["status --drive atlas --json"]);
    let text = &millpond.set_texts()[0];
    assert!(
        text.starts_with(PERSONS),
        "the person's settings stay as recorded:\n{text}"
    );
    let settings = read(text);
    let source = &settings["adapters"][SOURCE.adapter];
    assert_eq!(source[SOURCE.host].as_str(), Some("deneb"));
    assert_eq!(source[SOURCE.schedule].as_str(), Some("0 * * * *"));
    assert_eq!(entries(text), [entry(FIRST, "madswan/web")]);
    assert_eq!(
        settings["adapters"]["headwater"]["host"].as_str(),
        Some("vega"),
        "headwater's own source"
    );
    assert!(
        !text.contains(&format!("[adapters.{}.config]", SOURCE.adapter)),
        "the source's config is written with no header of its own:\n{text}"
    );
}

/// inbox-profile's "A source moved by a person".
#[test]
fn a_standing_source_keeps_its_host_and_schedule() {
    let millpond = Millpond::new();
    let moved = format!(
        r#"limit = 4096

[adapters.{adapter}]
host = "vega"
schedule = "*/30 * * * *"

[[adapters.{adapter}.config.follows]]
follow = "{FIRST}"
repository = "madswan/web"
packages = ["pkg:github/madswan/web"]
"#,
        adapter = SOURCE.adapter
    );
    millpond.recorded_as(&moved);
    assert_eq!(millpond.keep(&[first(), second()]), Ok(Kept::Recorded));
    assert_eq!(millpond.statuses(), Vec::<String>::new(), "a status asked");
    let text = &millpond.set_texts()[0];
    let settings = read(text);
    let source = &settings["adapters"][SOURCE.adapter];
    assert_eq!(source[SOURCE.host].as_str(), Some("vega"));
    assert_eq!(source[SOURCE.schedule].as_str(), Some("*/30 * * * *"));
    assert_eq!(settings["limit"].as_integer(), Some(4096));
    assert_eq!(
        entries(text),
        [entry(FIRST, "madswan/web"), entry(SECOND, "madswan/api")]
    );
}

/// inbox-profile's "The same follows in another order".
#[test]
fn settings_that_name_each_follow_record_nothing() {
    let millpond = Millpond::new();
    let both = format!(
        r#"[adapters.{adapter}]
host = "deneb"
schedule = "0 * * * *"

[[adapters.{adapter}.config.follows]]
follow = "{SECOND}"
repository = "madswan/api"
packages = ["pkg:github/madswan/api"]

[[adapters.{adapter}.config.follows]]
follow = "{FIRST}"
repository = "madswan/web"
packages = ["pkg:github/madswan/web"]
"#,
        adapter = SOURCE.adapter
    );
    millpond.recorded_as(&both);
    assert_eq!(millpond.keep(&[first(), second()]), Ok(Kept::Alike));
    assert_eq!(millpond.sets(), Vec::<String>::new());

    let none = Millpond::new();
    assert_eq!(none.keep(&[]), Ok(Kept::Alike));
    assert_eq!(none.sets(), Vec::<String>::new());
    assert_eq!(none.recorded(), None);
}

/// inbox-profile's "A follow ends, then the last".
#[test]
fn the_source_goes_when_no_follow_remains() {
    let millpond = Millpond::new();
    let both = format!(
        r#"{PERSONS}
[adapters.{adapter}]
host = "deneb"
schedule = "0 * * * *"

[[adapters.{adapter}.config.follows]]
follow = "{FIRST}"
repository = "madswan/web"
packages = ["pkg:github/madswan/web"]

[[adapters.{adapter}.config.follows]]
follow = "{SECOND}"
repository = "madswan/api"
packages = ["pkg:github/madswan/api"]

[policy]
hold = true
"#,
        adapter = SOURCE.adapter
    );
    millpond.recorded_as(&both);
    assert_eq!(millpond.keep(&[second()]), Ok(Kept::Recorded));
    let texts = millpond.set_texts();
    assert_eq!(entries(&texts[0]), [entry(SECOND, "madswan/api")]);

    assert_eq!(millpond.keep(&[]), Ok(Kept::Recorded));
    let texts = millpond.set_texts();
    assert_eq!(texts.len(), 2);
    assert!(!texts[1].contains(SOURCE.adapter), "{}", texts[1]);
    assert!(
        texts[1].starts_with(PERSONS),
        "the person's settings stay as recorded:\n{}",
        texts[1]
    );
    assert_eq!(read(&texts[1])["policy"]["hold"].as_bool(), Some(true));
}

/// inbox-profile's "Recorded, then refused".
#[test]
fn new_settings_are_recorded_by_millpond() {
    let millpond = Millpond::new();
    assert_eq!(millpond.keep(&[first()]), Ok(Kept::Recorded));
    assert_eq!(
        millpond.sets(),
        ["settings --drive atlas --set <file> --json"]
    );
    let texts = millpond.set_texts();
    assert_eq!(millpond.recorded().as_ref(), Some(&texts[0]));
    assert_eq!(millpond.temp_files(), 0, "a file stayed after its record");

    let refused = Millpond::new();
    refused.refuse(
        "set",
        "millpond: the settings: adapters.headwater-follows.schedule is missing\n",
    );
    assert_eq!(
        refused.keep(&[first()]),
        Err("the settings: adapters.headwater-follows.schedule is missing".to_string())
    );
    assert_eq!(refused.recorded(), None, "a refused set recorded");
    assert_eq!(refused.temp_files(), 0, "a file stayed after its refusal");
}

/// inbox-profile's "Text that does not parse".
#[test]
fn settings_that_are_no_toml_are_never_written_over() {
    let millpond = Millpond::new();
    millpond.recorded_as("limit = ");
    let refused = millpond
        .keep(&[first()])
        .expect_err("settings that are no TOML are refused");
    assert!(
        refused.contains("atlas") && refused.contains("TOML"),
        "{refused}"
    );
    assert_eq!(millpond.sets(), Vec::<String>::new());
    assert_eq!(millpond.recorded().as_deref(), Some("limit = "));
}

/// The inbox seam's harness over the profile and its stand-in.
struct Harness(Millpond);

impl InboxHarness for Harness {
    type Seam = MillpondInbox;

    fn seam(&self) -> &MillpondInbox {
        &self.0.inbox
    }

    fn drive(&self) -> String {
        "atlas".into()
    }

    fn refuse_next(&self, _drive: &str) -> String {
        self.0
            .refuse("read", "millpond: the store of atlas is held\n");
        "the store of atlas is held".into()
    }

    fn asked(&self) -> Option<Vec<(String, Vec<Follow>)>> {
        None
    }
}

/// inbox-profile's "The seam's scenarios"
/// (one-conformance-suite-holds-every-profile-to-flumes-contracts).
#[test]
fn the_inbox_scenarios_pass_over_the_profile() {
    pass_all("inbox", &inbox::scenarios(), || Harness(Millpond::new()));
}
