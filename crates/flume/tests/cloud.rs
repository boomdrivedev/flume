//! An attach proven against a running cloud, whose origin
//! `FLUME_CLOUD_ORIGIN` names; the person or the gate that runs
//! `flume:cloud` starts that cloud, and flume names nothing of how. Each
//! test is ignored unless named. The cloud's stand-in member makes a drive
//! and takes an attach code through the member's own routes, and a
//! scratch host attaches by them through the function `flume host attach`
//! calls, with the cloud itself and the host's key kept in a store in
//! memory, so the run needs no credential and touches no keychain.

use flume::host::attach::{attach, words, TheCloud};
use flume_core::Answer;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;
use weir_attach::{sync_token, HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;

/// A store in memory: each key by its name's account.
#[derive(Default)]
struct Memory(RefCell<BTreeMap<String, HostKey>>);

impl KeyStore for Memory {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .borrow_mut()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        Ok(self.0.borrow().get(name.account()).cloned())
    }
}

/// The running cloud's origin.
fn origin() -> String {
    std::env::var("FLUME_CLOUD_ORIGIN").unwrap_or_else(|_| {
        panic!("FLUME_CLOUD_ORIGIN is not set: it names the origin of a running cloud")
    })
}

/// A random UUID of version 4, a message's id.
fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into()
}

/// A post of the stand-in member's page to the member's own route `path`,
/// from the cloud's origin, which must answer 201.
fn post_as_member(path: &str, body: Value) -> Value {
    let origin = origin();
    let mut response = agent()
        .post(&format!("{origin}{path}"))
        .header("content-type", "application/json")
        .header("origin", &origin)
        .send(body.to_string().as_bytes())
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .unwrap_or_else(|error| panic!("{path}'s answer: {error}"));
    assert_eq!(status, 201, "{path} answered {status}: {text}");
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}'s JSON: {error}: {text}"))
}

/// A read of the stand-in member's page at the member's own route `path`,
/// from the cloud's origin, which must answer 200.
fn get_as_member(path: &str) -> Value {
    let origin = origin();
    let mut response = agent()
        .get(&format!("{origin}{path}"))
        .header("origin", &origin)
        .call()
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .unwrap_or_else(|error| panic!("{path}'s answer: {error}"));
    assert_eq!(status, 200, "{path} answered {status}: {text}");
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}'s JSON: {error}: {text}"))
}

/// The drive `atlas` the member makes, by its id, and an attach code the
/// member takes.
fn drive_and_code() -> (String, String) {
    let made = post_as_member(
        "/api/account/drives",
        json!({"messageId": uuid(), "name": "atlas"}),
    );
    let issued = post_as_member("/api/account/attach-codes", json!({"messageId": uuid()}));
    let drive = made["drive"].as_str().expect("the drive's id").to_string();
    let code = issued["code"].as_str().expect("the code").to_string();
    (drive, code)
}

/// A scratch host's folder of attachments, under a configuration folder of
/// its own.
fn scratch_accounts() -> PathBuf {
    let root = std::env::temp_dir().join(format!("flume-cloud-{}-{}", std::process::id(), uuid()));
    std::fs::create_dir_all(&root).expect("the scratch host");
    root.join("config").join("flume").join("accounts")
}

#[test]
#[ignore = "needs a running cloud, whose origin FLUME_CLOUD_ORIGIN names"]
fn an_attach_to_a_running_cloud() {
    let (drive, code) = drive_and_code();
    let accounts = scratch_accounts();
    let store = Memory::default();
    let answer = attach(
        &origin(),
        &code,
        false,
        &accounts,
        "studio",
        &TheCloud,
        Ok(&store),
    );
    println!("{}", answer.to_json());
    let Answer::Attached {
        host, drives, file, ..
    } = &answer
    else {
        panic!("not attached: {}", answer.to_json());
    };
    assert!(
        drives
            .iter()
            .any(|seen| seen.id == drive && seen.name.as_deref() == Some("atlas")),
        "the attach does not name the member's drive atlas: {}",
        answer.to_json()
    );

    let view = get_as_member("/api/account");
    let hosts = view["hosts"].as_array().cloned().unwrap_or_default();
    assert!(
        hosts.iter().any(|seen| seen["id"] == host.as_str()),
        "the Account does not name the host {host}: {view}"
    );

    // The store of the drive that the cloud speaks, as the attachment
    // crate's own proof asks: the cloud speaks flume's own store only once
    // its schema is pinned.
    let store_id = format!("test_{drive}");
    let words = words().expect("the words of host calls version 1");
    let token = sync_token(
        &words,
        Path::new(file),
        &store,
        &store_id,
        None,
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
    .unwrap_or_else(|error| panic!("no sync token for {store_id}: {error}"));
    assert_eq!(token.store(), store_id);
}
