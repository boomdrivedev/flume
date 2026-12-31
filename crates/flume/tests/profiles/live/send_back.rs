//! A real agent answers a send back: the pinned Claude Code under herdr and
//! the pinned boom over a scratch store of the walkthrough's own, whose
//! first owner ada is the test's member (tools/boom_store.rs). A stage that
//! delivers claims proposes one rule and sleeps; ada sends it back with a
//! note; the same session wakes with the note and proposes the next
//! version; ada accepts it, and the place goes on to its end
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
//!
//! What the agent writes is its own, so a try has two ways not to pass:
//!
//! - **Red**, a panic at once: flume's part is wrong, whatever the agent
//!   wrote. A version that waits in boom under the place's origin and that
//!   flume does not wait on; a wait that status gives wrongly; a next
//!   version that names neither the version before it nor the note on it; the
//!   note in the agent's prompt twice or not at all; a session that was not
//!   carried; anything asked of the caller; an accept that does not take the
//!   place on. A lost or never begun agent is red too, as in every live
//!   walkthrough.
//! - **A try again**, on a fresh place: the agent did something else than
//!   asked. It proposed nothing in its time, another claim or several, asked
//!   a question, withdrew its version, or proposed more versions than one a
//!   turn.
//!
//! After [`TRIES`] tries that each ended so, the test fails and says that
//! nothing was shown, with what each agent did.

use super::boom_store::Store;
use super::walk::{stage, BINDING};
use super::walkthroughs::user_turns;
use super::Live;
use flume::profiles::agent::claude::record::Record;
use flume_seams::Identity;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The kind whose one stage proposes a rule.
pub const KIND: &str = "rule";

/// The stage that proposes it.
const STAGE: &str = "propose";

/// The kind's declaration: one stage that delivers claims, of a kind that
/// lands nothing, so an accept takes its place to its end and no second
/// agent runs.
const DECLARED: &str = r#"[kinds.rule]
version = 1
branch = "rule"
starts_unready = true
lands = false

[[kinds.rule.stages]]
name = "propose"
prompt = "prompts/propose.md"
deliverables = ["claims"]
policy = "manual"
agents = [{}]
"#;

/// The drive of a launch that names none, whose store the scratch one is.
const DRIVE: &str = "local";

/// The name Boom registers the walkthrough's repository by, and the remote
/// it knows it by: boom takes no path as a remote, so the repository has
/// this one beside its `origin`, and nothing ever reaches it.
const REGISTERED: (&str, &str) = ("parcels", "https://example.invalid/acme/parcels.git");

/// The words of ada's note.
const NOTE: &str = "Say working days, since the shop is shut on Sundays.";

/// How many places are tried before the test says that nothing was shown.
const TRIES: [&str; 3] = ["one", "two", "three"];

/// The minutes an agent has for one version.
const TURN: u64 = 10;

/// What a try came to: shown whole, or what the agent did in place of what
/// it was asked.
type Tried<T> = Result<T, String>;

/// ada's scratch store and the `boom` that reaches it alone.
struct Claims {
    store: Store,
    /// A `boom` of the scratch's own, which the agent runs by its path. An
    /// agent starts from the login environment, which names neither the
    /// pinned boom nor the walkthrough's folders.
    program: PathBuf,
}

impl Claims {
    /// The scratch store of the walkthrough's home, where flume's own boom
    /// reads the drive `local`, with the repository registered and its
    /// binding naming boom.
    fn of(live: &Live) -> Claims {
        let repository = &live.walk.repository;
        repository.git(&["remote", "add", "claims", REGISTERED.1]);
        repository.write(
            ".config/flume.toml",
            &format!("{BINDING}claims = \"boom\"\n"),
        );
        repository.commit("the store of claims bound");
        repository.git(&["push", "--quiet", "origin", "main"]);

        let home = live.walk.home();
        let env: Vec<(String, String)> = [
            ("HOME", home.to_path_buf()),
            ("XDG_DATA_HOME", home.join("data")),
            ("XDG_CONFIG_HOME", home.join("config")),
            ("XDG_STATE_HOME", home.join("state")),
        ]
        .into_iter()
        .map(|(name, dir)| (name.to_string(), dir.to_string_lossy().into_owned()))
        .collect();
        let folder = repository.scratch.path("claims");
        let program = folder.join("agent/boom");
        std::fs::create_dir_all(program.parent().expect("a folder")).expect("the agent's folder");
        std::fs::write(&program, script(&pinned_boom(), &env)).expect("the agent's boom");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("it runs");
        Claims {
            store: Store::made(&folder, &repository.dir, DRIVE, env, REGISTERED),
            program,
        }
    }

    /// Each version of `claim`, none where boom holds no such claim.
    fn versions(&self, claim: &str) -> Vec<Value> {
        let (shown, held) = self.store.ran(&BTreeMap::new(), &["show", claim]);
        match held {
            true => shown["versions"].as_array().cloned().unwrap_or_default(),
            false => vec![],
        }
    }

    /// The versions of `claim` that wait under the id `origin`, as
    /// `<claim>@<version>`.
    fn waiting(&self, claim: &str, origin: &str) -> Vec<String> {
        self.versions(claim)
            .iter()
            .filter(|version| version["status"] == "proposed")
            .filter_map(|version| Some(format!("{claim}@{}", version["version"].as_str()?)))
            .filter(|version| {
                let shown = self.store.boom(&["show", version]);
                let origins = shown["origin"].as_array().into_iter().flatten();
                let by_origin = origins
                    .filter_map(|of| of["elaboration"].as_str())
                    .any(|of| of == origin);
                by_origin || shown["correlation"] == origin
            })
            .collect()
    }
}

/// The first `boom` on `PATH`, which the devenv shell gives.
fn pinned_boom() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join("boom"))
        .find(|candidate| candidate.is_file())
        .expect("a boom on PATH: run in the devenv shell")
}

/// A shell script that runs `boom` with `env` and with no drive or
/// repository of a caller's.
fn script(boom: &Path, env: &[(String, String)]) -> String {
    let given: String = env
        .iter()
        .map(|(name, value)| format!("export {name}='{value}'\n"))
        .collect();
    format!(
        "#!/bin/sh\nunset BOOM_DRIVE BOOM_REPOSITORY\n{given}exec '{}' \"$@\"\n",
        boom.display()
    )
}

/// The kind's declaration written with its prompt, which names the agent's
/// `boom`: its file.
fn declared(live: &Live, boom: &Path) -> String {
    let file = live.walk.repository.scratch.path("kinds/kinds.toml");
    let prompts = file.parent().expect("a folder").join("prompts");
    std::fs::create_dir_all(&prompts).expect("the kind's folder");
    std::fs::write(&file, DECLARED).expect("the kind");
    let boom = boom.display();
    std::fs::write(
        prompts.join("propose.md"),
        format!(
            "Propose one rule to Boom, the store of claims, and end your turn. A person answers it.\n\n\
             {{{{brief}}}}\n\n\
             Boom's program is `{boom}`. Run it by that path, never as plain `boom`. Write no file and make no commit.\n\n\
             The command is `{boom} propose invariant <name> \"<statement>\" --provenance walkthrough`, with what flume says below of the origin.\n\n\
             Where the person sends the version back, propose one next version of the same claim. Add `--amends <version>`, the part after the `@` of the version that was sent back, and `--answers <note>=<words>` for each note. `{boom} show <name>` gives the name of each note. Then end your turn again.\n"
        ),
    )
    .expect("the kind's prompt");
    file.to_string_lossy().into_owned()
}

/// The versions that status says the stage waits on the person with.
fn waiting(status: &Value) -> Vec<String> {
    stage(status, STAGE)["round"]["waiting"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|version| version.as_str().map(str::to_string))
        .collect()
}

/// Waits until the place waits on the person with a version of `claim` that
/// is not `before`: its status and that version, `<claim>@<version>`.
fn proposed(
    live: &Live,
    claims: &Claims,
    place: &str,
    claim: &str,
    before: Option<&str>,
) -> Tried<(Value, String)> {
    let new = |status: &Value| {
        let waits = waiting(status);
        !waits.is_empty() && waits.iter().all(|version| Some(version.as_str()) != before)
    };
    let came = live.came(place, TURN, Duration::from_secs(5), |status| {
        if status.is_null() {
            return true;
        }
        let of = stage(status, STAGE);
        let resumed = of["resumes"].as_array().is_some_and(|all| !all.is_empty());
        if resumed && of["state"] != "hibernating" {
            assert_ne!(
                status["line"]["state"], "waits on the person's round",
                "status says that a woken agent waits on the person: {status}"
            );
        }
        new(status) || of["state"] == "ended_short"
    });
    let (Ok(status) | Err(status)) = came;
    if status.is_null() {
        let versions = claims.versions(claim);
        assert!(
            versions.iter().any(|of| of["status"] == "withdrawn"),
            "the place went with nothing withdrawn: {versions:?}"
        );
        return Err("the agent withdrew its version".into());
    }
    if new(&status) {
        let waits = waiting(&status);
        return match waits.as_slice() {
            [one] if one.starts_with(&format!("{claim}@")) => Ok((status, one.clone())),
            _ => Err(format!("the agent proposed {waits:?}, not one {claim}")),
        };
    }

    // Nothing new waits by status. It is flume's fault only where boom holds
    // a version of this place that an agent at rest left for the person.
    let end = &stage(&status, STAGE)["end"];
    let asked = stage(&status, STAGE)["state"] == "ended_short" && end["no_round_on"].is_null();
    if asked {
        return Err(format!("the agent stopped short: {}", end["words"]));
    }
    if status["agent"]["state"] == "working" {
        return Err(format!("the agent still worked after {TURN} minutes"));
    }
    let origin = status["claims_origin"].as_str().unwrap_or_default();
    let held = claims.waiting(claim, origin);
    assert!(
        held.is_empty(),
        "{held:?} waits in boom under {origin}, and status gives no wait on it: {status}"
    );
    Err(format!(
        "the agent proposed no version under {origin}: {}",
        status["agent"]["last_words"]
    ))
}

/// Status says that the place waits on the person with `version` alone,
/// after `resumes` send backs, and asks nothing of its caller.
fn waits_on_the_person(status: &Value, version: &str, resumes: usize) {
    let of = stage(status, STAGE);
    assert_eq!(
        (
            &of["state"],
            &of["hibernated"]["why"],
            &of["round"]["waiting"],
            &of["starts"],
            of["resumes"].as_array().map_or(0, Vec::len),
            &status["line"]["state"],
        ),
        (
            &json!("hibernating"),
            &json!("round"),
            &json!([version]),
            &json!(1),
            resumes,
            &json!("waits on the person's round"),
        ),
        "{status}"
    );
    assert!(
        of["round"]["unread"].is_null(),
        "the round was not read: {status}"
    );
    asks_nothing(status);
}

/// Nothing is asked of the place's caller: no move waits on it, no end was
/// told, and no message was recorded.
fn asks_nothing(status: &Value) {
    assert!(
        status["waiting_on"].is_null() && status["stalled"] == false,
        "the place waits on its caller: {status}"
    );
    for told in ["ends", "messages"] {
        assert!(
            status[told].as_array().is_none_or(Vec::is_empty),
            "the place has {told}: {status}"
        );
    }
}

/// The version's own part of `<claim>@<version>`.
fn bare(version: &str) -> &str {
    version.rsplit('@').next().unwrap_or(version)
}

/// One try on the place `place`, whose agent is to propose `claim`.
fn tried(live: &Live, claims: &Claims, name: &str, place: &str, claim: &str) -> Tried<()> {
    let boom = &claims.store;
    let key = boom.key();
    let (status, first) = proposed(live, claims, place, claim, None)?;
    waits_on_the_person(&status, &first, 0);

    let noted = boom.boom(&["note", &first, "--paragraph", "0", NOTE, "--key", &key]);
    boom.boom(&["reject", &first, "--send-back", "--key", &key]);
    let (status, next) = proposed(live, claims, place, claim, Some(&first))?;
    waits_on_the_person(&status, &next, 1);

    // The next version names the one before it: as the version it amends, or
    // by its answer to the note on it, which boom asks of each.
    let versions = claims.versions(claim);
    if versions.len() > 2 {
        return Err(format!("the agent proposed more than asked: {versions:?}"));
    }
    let shown = boom.boom(&["show", &next]);
    let answers = shown["answers"].as_array().into_iter().flatten();
    let answered = answers.map(|of| &of["note"]).any(|of| *of == noted["note"]);
    assert!(
        shown["base"] == bare(&first) || answered,
        "{next} names neither {first} nor the note on it: {shown}"
    );

    // The same session was woken by the round, and its prompt gives the note
    // once.
    let resumed = &stage(&status, STAGE)["resumes"][0];
    assert_eq!(
        (&resumed["by"], &resumed["conversation"]["carried"]),
        (&json!("round"), &json!(true)),
        "{status}"
    );
    let identity: Identity =
        serde_json::from_value(resumed["identity"].clone()).expect("the woken agent's identity");
    let started = Record::at(&live.folder(place), &identity)
        .started()
        .expect("the woken agent's started ack");
    let turns = user_turns(&started.transcript_path, 0);
    let given: Vec<&String> = turns.iter().filter(|turn| turn.contains(NOTE)).collect();
    assert!(
        matches!(given.as_slice(), [one] if one.matches(NOTE).count() == 1 && one.contains(&first)),
        "the note on {first} is not in the agent's prompt once: {turns:?}"
    );

    // The accept takes the place to its kind's end, and its caller is told
    // of each end once and asked nothing.
    boom.boom(&["accept", &next, "--key", &key]);
    live.until(place, "its end after the accept", 5, Value::is_null);
    let place = format!("{KIND}--{name}");
    let inbox = live.walk.flume(&["inbox", &place, "--recipient", "caller"])["inbox"].clone();
    let told: Vec<&Value> = inbox["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|end| &end["end"]["key"])
        .collect();
    assert_eq!(
        told,
        ["stage/propose/1/delivered", "over/done"],
        "what the caller was told: {inbox}"
    );
    let shown = boom.boom(&["show", claim]);
    assert_eq!(shown["accepted"], bare(&next), "{shown}");
    assert_eq!(claims.versions(claim).len(), 2, "{shown}");
    Ok(())
}

#[test]
fn a_send_back_wakes_claude_code_which_proposes_the_next_version() {
    let live = Live::new("live-back");
    let claims = Claims::of(&live);
    let kinds = declared(&live, &claims.program);
    let mut did = vec![];
    for name in TRIES {
        let claim = format!("parcels-leave-in-time-{name}");
        let brief = format!(
            "Propose the invariant `{claim}` with the statement \"Each parcel leaves the shop within two days.\""
        );
        let words = ["--brief", &brief, "--kinds", &kinds];
        let place = live.walk.launch(KIND, name, &words);
        match tried(&live, &claims, name, &place, &claim) {
            Ok(()) => return,
            Err(words) => {
                eprintln!("a try again, {name}: {words}");
                did.push(format!("{name}: {words}"));
                // A place that its agent's own withdrawal ended is gone.
                live.walk.flume_ran(&["drop", &place, "--force"]);
            }
        }
    }
    panic!(
        "nothing was shown of flume, right or wrong: no agent did what it was asked. Run it again.\n{}",
        did.join("\n")
    );
}
