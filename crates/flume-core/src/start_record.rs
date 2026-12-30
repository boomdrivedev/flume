//! A start's record of what its agent is to run under
//! (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word):
//! the program its settings resolved, its account, and each variable's
//! digest keyed by the start's secret, never a value. The agent program's
//! own word that it started is compared with it, and an agent that began
//! otherwise is not the stage's.

use crate::command::{run_folder, run_name};
use flume_seams::{AccountHeld, Identity, Secret, StartRecord};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::BTreeMap;

/// The variable naming an agent's start, its identity
/// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
pub const AGENT_VARIABLE: &str = "FLUME_AGENT";

/// The variable naming the place an agent works in, its location.
pub const PLACE_VARIABLE: &str = "FLUME_PLACE";

/// The variable naming a command stage's place by its id in flume's
/// store, the `store_id` status gives it
/// (a-place-is-named-in-flumes-store-by-its-trace).
pub const PLACE_ID_VARIABLE: &str = "FLUME_PLACE_ID";

/// The variable giving a command stage's run, while its place's newest
/// submission stands in conflict, the base's revision that the merge
/// queue tested against; no other start is given it
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
pub const CONFLICT_REVISION_VARIABLE: &str = "FLUME_CONFLICT_REVISION";

/// The variable naming the stage an agent works.
pub const STAGE_VARIABLE: &str = "FLUME_STAGE";

/// The variable naming the file of a start's record ([`record_path`]),
/// which no start's record holds: its reader takes a file only from the
/// start it is of.
pub const RECORD_VARIABLE: &str = "FLUME_RECORD";

/// The variable naming the recipient that a command of flume's acts as. Each
/// start of an agent and of a command's run is given its own place's address
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub const RECIPIENT_VARIABLE: &str = "FLUME_RECIPIENT";

/// The variable giving each agent, but one whose store of claims takes none,
/// the correlation id that boom writes on each version it proposes: the elaboration that its place runs, else the
/// place's own id
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
pub const CORRELATION_VARIABLE: &str = "BOOM_CORRELATION";

/// Each variable that is one start's alone, so nothing that outlives the
/// start or is no part of it, as a terminal's server, is started with one.
pub const OF_ONE_START: [&str; 9] = [
    RECIPIENT_VARIABLE,
    AGENT_VARIABLE,
    "FLUME_SECRET",
    PLACE_VARIABLE,
    PLACE_ID_VARIABLE,
    STAGE_VARIABLE,
    RECORD_VARIABLE,
    CONFLICT_REVISION_VARIABLE,
    CORRELATION_VARIABLE,
];

/// The start's record within its run's folder.
const RECORD: &str = "record.json";

/// The variables a terminal sets for its own sake, which no start's
/// record holds whatever gives them.
pub const TERMINALS_OWN: [&str; 2] = ["PATH", "SHELL"];

/// The variables of an agent's telemetry flume sets while it sends, over
/// what its account gives there, which no start's record holds and no
/// started ack compares, so telemetry changes no ack; an account's value
/// of either is named with its layer as any of its variables is.
pub const TELEMETRYS_OWN: [&str; 2] = ["OTEL_RESOURCE_ATTRIBUTES", "TRACEPARENT"];

/// A variable's digest for a start: HMAC-SHA256 keyed by the start's
/// secret over the variable's name, a zero byte and its value, in hex, so
/// no value is kept and no guessed value is tested without the secret.
pub fn variable_digest(secret: &Secret, name: &str, value: &str) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.0.as_bytes()).expect("HMAC takes a key of any size");
    mac.update(name.as_bytes());
    mac.update(&[0]);
    mac.update(value.as_bytes());
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The record of a start of `program` under `account`, whose environment
/// is `env`, each value read against the login environment, for
/// `identity` in the place at `location`, keyed by `secret`; the
/// variables the program keeps from the processes it starts, `withheld`,
/// left out with the terminal's own. It names no mode: the claim sets the
/// value the start's resolution mapped.
pub(crate) fn start_record(
    program: &str,
    account: Option<&AccountHeld>,
    env: &BTreeMap<String, String>,
    withheld: &[String],
    identity: &Identity,
    location: &str,
    secret: &Secret,
) -> StartRecord {
    let identity_text = identity.to_string();
    let flumes = [
        (AGENT_VARIABLE, identity_text.as_str()),
        (PLACE_VARIABLE, location),
        (STAGE_VARIABLE, identity.stage.as_str()),
    ];
    let env = env
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .filter(|(name, _)| {
            *name != RECORD_VARIABLE
                && !TERMINALS_OWN.contains(name)
                && !TELEMETRYS_OWN.contains(name)
                && !withheld.iter().any(|kept| kept == name)
        })
        .chain(flumes)
        .map(|(name, value)| (name.to_string(), variable_digest(secret, name, value)))
        .collect();
    StartRecord {
        program: program.to_string(),
        account: account.map(|account| account.name.clone()),
        env,
        mode: None,
        session: None,
    }
}

/// The file of the record of the start under `identity`, in its run's
/// folder of the place's own folder `folder`. The identity names a resume
/// too, so each resume's record has a file of its own.
pub fn record_path(folder: &str, identity: &Identity) -> String {
    format!("{}/{RECORD}", run_folder(folder, identity))
}

/// The place's own folder and the start's record, read from the file at
/// `path` that [`RECORD_VARIABLE`] names. It is given only to the start it
/// is of: the file is named for `identity`, and the record's digest of
/// [`AGENT_VARIABLE`] is the one that `identity` and `secret` make. It
/// asks flume host nothing
/// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
pub fn read_record(
    path: &str,
    identity: &str,
    secret: &Secret,
) -> Result<(String, StartRecord), String> {
    let folder = path
        .strip_suffix(&format!("/{}/{RECORD}", run_name(identity)))
        .ok_or_else(|| format!("{path} is not the file of {identity}'s record"))?;
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let record: StartRecord = serde_json::from_str(&text)
        .map_err(|error| format!("{path} holds no start's record: {error}"))?;
    if record.env.get(AGENT_VARIABLE) != Some(&variable_digest(secret, AGENT_VARIABLE, identity)) {
        return Err(format!("the secret is not {identity}'s start's"));
    }
    Ok((folder.to_string(), record))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Identity {
        Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        }
    }

    #[test]
    fn a_digest_is_keyed_by_the_secret_and_names_its_variable() {
        let one = Secret("one".into());
        let digest = variable_digest(&one, "HOME_DIR", "/s/work-1");
        assert_eq!(digest.len(), 64);
        assert_ne!(
            digest,
            variable_digest(&Secret("two".into()), "HOME_DIR", "/s/work-1")
        );
        assert_ne!(digest, variable_digest(&one, "OTHER_DIR", "/s/work-1"));
        assert_ne!(digest, variable_digest(&one, "HOME_DIR", "/s/work-2"));
        assert_ne!(
            variable_digest(&one, "A", "BC"),
            variable_digest(&one, "AB", "C"),
            "the zero byte parts the name from the value"
        );
    }

    #[test]
    fn the_record_covers_the_environment_and_flumes_variables_and_no_terminals_or_withheld() {
        let secret = Secret("s".into());
        let env = BTreeMap::from([
            ("HOME_DIR".to_string(), "/s/work-1".to_string()),
            ("PATH".to_string(), "/bin".to_string()),
            ("SHELL".to_string(), "/bin/sh".to_string()),
            ("AGENT_TOKEN".to_string(), "t".to_string()),
            (
                "OTEL_RESOURCE_ATTRIBUTES".to_string(),
                "team=ops".to_string(),
            ),
            (
                "TRACEPARENT".to_string(),
                "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01".to_string(),
            ),
        ]);
        let record = start_record(
            "agent",
            None,
            &env,
            &["AGENT_TOKEN".to_string()],
            &identity(),
            "/r/places/fix--one",
            &secret,
        );
        assert_eq!(
            record.env.keys().collect::<Vec<_>>(),
            vec!["FLUME_AGENT", "FLUME_PLACE", "FLUME_STAGE", "HOME_DIR"]
        );
        assert_eq!(
            record.env["FLUME_PLACE"],
            variable_digest(&secret, "FLUME_PLACE", "/r/places/fix--one")
        );
        assert_eq!(
            record.env["FLUME_AGENT"],
            variable_digest(&secret, "FLUME_AGENT", "flume:r1:fix--one:code:1")
        );
        assert_eq!(record.program, "agent");
        assert_eq!(record.account, None);
    }

    #[test]
    fn an_accounts_telemetry_variables_are_in_no_record() {
        // An account's OTEL_RESOURCE_ATTRIBUTES and TRACEPARENT stay out
        // of the record beside its own variable's digest, since flume
        // rewrites the first while it sends.
        let secret = Secret("s".into());
        let account = AccountHeld {
            pool: "main".into(),
            name: "work-1".into(),
            from: flume_seams::AccountFrom::Strategy,
            pool_from: Some(flume_seams::PoolFrom::Host),
        };
        let env = BTreeMap::from([
            ("HOME_DIR".to_string(), "/s/work-1".to_string()),
            (
                "OTEL_RESOURCE_ATTRIBUTES".to_string(),
                "team=ops".to_string(),
            ),
            (
                "TRACEPARENT".to_string(),
                "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01".to_string(),
            ),
        ]);
        let record = start_record(
            "agent",
            Some(&account),
            &env,
            &[],
            &identity(),
            "/r/places/fix--one",
            &secret,
        );
        assert_eq!(
            record.env.keys().collect::<Vec<_>>(),
            vec!["FLUME_AGENT", "FLUME_PLACE", "FLUME_STAGE", "HOME_DIR"]
        );
        assert_eq!(
            record.env["HOME_DIR"],
            variable_digest(&secret, "HOME_DIR", "/s/work-1")
        );
        assert_eq!(record.account.as_deref(), Some("work-1"));
    }

    #[test]
    fn a_record_file_is_read_only_by_its_own_start() {
        let scratch = std::env::temp_dir().join(format!("flume-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let folder = scratch.to_string_lossy().into_owned();
        let (one, secret) = (identity(), Secret("s".into()));
        let record = start_record(
            "agent",
            None,
            &BTreeMap::from([("HOME_DIR".to_string(), "/s/work-1".to_string())]),
            &[],
            &one,
            "/r/places/fix--one",
            &secret,
        );
        let write = |identity: &Identity, text: &str| {
            let path = record_path(&folder, identity);
            std::fs::create_dir_all(run_folder(&folder, identity)).expect("the run's folder");
            std::fs::write(&path, text).expect("the record");
            path
        };
        let text = serde_json::to_string(&record).expect("the record as JSON");
        let path = write(&one, &text);
        let resumed = Identity {
            resume: 1,
            ..one.clone()
        };
        let gone = record_path(&folder, &resumed);
        assert_ne!(gone, path, "a resume's file is its own");
        let own = read_record(&path, &one.to_string(), &secret);
        let another_secret = read_record(&path, &one.to_string(), &Secret("t".into()));
        let another_identity = read_record(&path, &resumed.to_string(), &secret);
        let no_file = read_record(&gone, &resumed.to_string(), &secret);
        // The first start's record in a file named for the resume.
        let copied = write(&resumed, &text);
        let anothers_record = read_record(&copied, &resumed.to_string(), &secret);
        let no_record = write(&resumed, "{}");
        let no_record = read_record(&no_record, &resumed.to_string(), &secret);
        let _ = std::fs::remove_dir_all(&scratch);

        assert_eq!(own, Ok((folder, record)));
        assert!(another_secret.is_err(), "another secret");
        assert!(another_identity.is_err(), "another identity");
        assert!(no_file.is_err(), "no file");
        assert!(anothers_record.is_err(), "another start's record");
        assert!(no_record.is_err(), "a file that is no record");
    }
}
