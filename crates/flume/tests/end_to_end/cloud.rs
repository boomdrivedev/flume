//! An attach, and the host's socket, proven against a running cloud, whose
//! origin `FLUME_CLOUD_ORIGIN` names; the person or the gate that runs
//! `flume:cloud` starts that cloud, and flume names nothing of how. Each
//! test is ignored unless named. The drive is one that the cloud's own signer
//! made, whose id `FLUME_CLOUD_DRIVE` names, since a drive's make takes its
//! member's signed start. The cloud's stand-in member takes an attach code
//! through the member's own route, and a scratch host attaches by it
//! through the function `flume host attach` calls, with the cloud itself and the host's key kept in a store in
//! memory, so the run needs no credential and touches no keychain. The
//! scratch host then holds its socket by the function `flume host` holds
//! each account's socket with.

use crate::common::{cores_of_no_place, relays_of_no_place, stopped, KeyRead};
use flume::host::attach::{attach, labels, Accounts, Names, TheCloud};
use flume::host::socket::{self, Attached, Capacities};
use flume::resident::Say;
use flume_core::{Answer, HostCapacity, StreamCapacity};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use time::OffsetDateTime;
use weir_attach::{sync_token, HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;
use weir_resident::tasks::Tasks;

/// A store in memory, `Send` and `Sync`: each key by its name's account.
#[derive(Default)]
struct Memory(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for Memory {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read<'a>(&'a self, name: &'a KeyName, _: &'a Halt) -> KeyRead<'a> {
        let key = self.0.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(key)))
    }
}

/// `call` run to its end on a runtime of one thread, as the command's own
/// attach runs.
fn on_a_runtime<T>(call: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(call)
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

/// The stand-in member's first account, by its id.
fn account() -> String {
    let listed = get_as_member("/session/accounts");
    let id = listed["accounts"][0]["id"].as_str();
    id.expect("the member's account").to_string()
}

/// The drive made for this run, by its id, and an attach code that the
/// member takes.
fn drive_and_code() -> (String, String) {
    let drive = std::env::var("FLUME_CLOUD_DRIVE").unwrap_or_else(|_| {
        panic!("FLUME_CLOUD_DRIVE is not set: it names a drive of the member's account")
    });
    let issued = post_as_member(
        &format!("/api/accounts/{}/attach-codes", account()),
        json!({"messageId": uuid()}),
    );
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
    let answer = on_a_runtime(attach(
        &origin(),
        &code,
        false,
        &accounts,
        Names {
            given: None,
            system: "studio",
        },
        &TheCloud,
        Ok(&store),
    ));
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
            .any(|seen| seen.id == drive && seen.name.is_some()),
        "the attach does not name the member's drive {drive}: {}",
        answer.to_json()
    );

    let view = get_as_member(&format!("/api/accounts/{}", account()));
    let hosts = view["hosts"].as_array().cloned().unwrap_or_default();
    assert!(
        hosts.iter().any(|seen| seen["id"] == host.as_str()),
        "the Account does not name the host {host}: {view}"
    );

    // The store of the drive that the cloud speaks, as the attachment
    // crate's own proof asks: the cloud speaks flume's own store only once
    // its schema is pinned.
    let store_id = format!("test_{drive}");
    let labels = labels().expect("the labels of host calls version 1");
    // weir's ask is async on its caller's runtime, here one of one thread.
    let token = on_a_runtime(sync_token(
        &labels,
        Path::new(file),
        &store,
        &store_id,
        None,
        OffsetDateTime::now_utc(),
        &Halt::default(),
    ))
    .unwrap_or_else(|error| panic!("no sync token for {store_id}: {error}"));
    assert_eq!(token.store(), store_id);
}

/// The scratch host's socket at a running cloud: attached as
/// `an_attach_to_a_running_cloud` attaches it, it holds its socket as
/// flume host holds each account's, carrying a capacity whose stream
/// `default` has a room of 3, and the account's view names the host
/// `alive` with that capacity within 60 seconds
/// (a-host-has-no-runner, each-host-has-one-host-object,
/// flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once).
#[test]
#[ignore = "needs a running cloud, whose origin FLUME_CLOUD_ORIGIN names"]
fn the_host_alive_with_its_streams_at_a_running_cloud() {
    let (_drive, code) = drive_and_code();
    let folder = scratch_accounts();
    let store = Arc::new(Memory::default());
    let answer = on_a_runtime(attach(
        &origin(),
        &code,
        false,
        &folder,
        Names {
            given: None,
            system: "studio",
        },
        &TheCloud,
        Ok(store.as_ref()),
    ));
    println!("{}", answer.to_json());
    let Answer::Attached { host, file, .. } = &answer else {
        panic!("not attached: {}", answer.to_json());
    };
    let accounts = Accounts {
        folder,
        keys: store,
        labels: labels().expect("the labels of host calls version 1"),
    };
    let mut capacities = Capacities::new();
    capacities.read(HostCapacity {
        running: 1,
        bound: Some(4),
        room: Some(3),
        streams: vec![StreamCapacity {
            name: "default".into(),
            priority: 0,
            running: 1,
            bound: Some(4),
            room: Some(3),
            waiting: vec![],
        }],
    });
    let runtime = weir_resident::tasks::runtime(8).expect("a runtime");
    let tasks = Tasks::new();
    let say: Say = Arc::new(|line| println!("{line}"));
    let attached = Attached::of(&accounts, Path::new(file));
    let follow = capacities.follow();
    let holding = tasks.clone();
    runtime.block_on(async {
        // No client gives this host repositories, and no keeper records a
        // drive's follows.
        // No version and no kind goes, and no place is there to relay: the
        // cloud's proof here is the capacity alone.
        let (_given, none) =
            tokio::sync::watch::channel(flume::host::repositories::Tells::default());
        let (_versioned, versions) = tokio::sync::watch::channel(None);
        let (_locked, kinds) = tokio::sync::watch::channel(None);
        let reports = socket::HostReports {
            versions,
            kinds,
            relays: relays_of_no_place(),
            cores: cores_of_no_place(),
        };
        let (follows, _unheard) = flume::host::follows::Follows::channel();
        tasks.spawn(move |_| socket::hold(attached, follow, reports, none, follows, holding, say));
    });

    let alive = |view: &Value| {
        view["hosts"].as_array().is_some_and(|hosts| {
            hosts.iter().any(|seen| {
                seen["id"] == host.as_str()
                    && seen["presence"] == "alive"
                    && seen["capacity"]["streams"]
                        .as_array()
                        .is_some_and(|streams| {
                            streams
                                .iter()
                                .any(|stream| stream["name"] == "default" && stream["room"] == 3)
                        })
            })
        })
    };
    let end = Instant::now() + Duration::from_secs(60);
    let read = || get_as_member(&format!("/api/accounts/{}", account()));
    let mut view = read();
    while !alive(&view) {
        assert!(
            Instant::now() < end,
            "the Account does not name the host {host} alive with default at a room of 3 within 60 seconds: {view}"
        );
        std::thread::sleep(Duration::from_secs(1));
        view = read();
    }
    runtime.block_on(stopped(&tasks));
}
