//! The attach that `flume host attach` runs, through weir's own call to
//! the cloud's Worker, against a stand-in for the Worker on the loopback:
//! the host.toml it writes is weir's whole, each drive with the stores the
//! Worker's answer gives it, and flume writes no part of it. The host's key
//! is kept in a store in memory, so the run needs no credential and
//! touches no keychain.

use crate::common::{KeyRead, Scratch};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use flume::host::attach::{attach, Names, TheCloud};
use flume_core::Answer;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::future::Future;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Mutex;
use std::thread::JoinHandle;
use weir_attach::{read_attachment, HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;

/// A store in memory: each key by its name's account.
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

/// The stores that the stand-in's cloud keeps for the drive `atlas`.
const ATLAS_STORES: [&str; 3] = ["flume", "notes", "timber"];

/// A stand-in for the cloud's Worker: it takes one request on the loopback
/// and answers it as the Worker answers an attach, the host named by the
/// key the request sent, of the account `acct-1`, with the drive `atlas`,
/// whose stores are [`ATLAS_STORES`], and the drive `bare`, which holds
/// none. Its thread gives the request's line and its body.
fn worker() -> (String, JoinHandle<(String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port on the loopback");
    let origin = format!("http://{}", listener.local_addr().expect("the port"));
    let served = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the attach's connection");
        let mut reader = BufReader::new(stream.try_clone().expect("the stream"));
        let mut line = String::new();
        reader.read_line(&mut line).expect("the request's line");
        let mut length = 0;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).expect("a header");
            let header = header.trim_end();
            if header.is_empty() {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                if name.trim().eq_ignore_ascii_case("content-length") {
                    length = value.trim().parse().expect("the body's length");
                }
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).expect("the body");
        let request: Value = serde_json::from_slice(&body).expect("the body's JSON");
        let key = URL_SAFE_NO_PAD
            .decode(request["key"].as_str().expect("the key sent"))
            .expect("the key's base64");
        // The host's id, as the Worker derives it: `hst-` and the first 32
        // lowercase hex digits of the SHA-256 digest of the key's bytes.
        let host: String = std::iter::once("hst-".to_string())
            .chain(
                Sha256::digest(&key)[..16]
                    .iter()
                    .map(|byte| format!("{byte:02x}")),
            )
            .collect();
        let answer = json!({
            "host": host,
            "account": "acct-1",
            "drives": [
                {"id": "drv-0d4f", "name": "atlas", "stores": ATLAS_STORES},
                {"id": "drv-7a21", "name": "bare", "stores": []}
            ]
        })
        .to_string();
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}",
            answer.len()
        )
        .expect("the answer");
        stream.flush().expect("the answer sent");
        (line.trim_end().to_string(), request)
    });
    (origin, served)
}

/// host-attachment's "Each drive's stores, through weir's call": an attach
/// whose Worker answers the drive `atlas` with the stores `flume`,
/// `notes` and `timber`, and the drive `bare` with none, writes
/// `stores = ["flume", "notes", "timber"]` for `atlas` and
/// `stores = []` for `bare` into the account's host.toml, which weir reads
/// as syncing each of those stores for `atlas` and none for `bare`
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[test]
fn an_attach_writes_each_drives_stores_through_weirs_call() {
    let scratch = Scratch::new("attach-stores");
    let accounts = scratch.path("config/flume/accounts");
    let (origin, served) = worker();
    let store = Memory::default();
    let answer = on_a_runtime(attach(
        &origin,
        "bda1.acct-1.code-7f3a.c2VjcmV0",
        false,
        &accounts,
        Names {
            given: None,
            system: "studio",
        },
        &TheCloud,
        Ok(&store),
    ));
    let (line, request) = served.join().expect("the stand-in's thread");
    assert_eq!(line, "POST /host/v7/attach HTTP/1.1", "{request}");
    assert_eq!(request["machine"], "studio", "{request}");
    let Answer::Attached { file, .. } = &answer else {
        panic!("not attached: {}", answer.to_json());
    };
    let file = std::path::Path::new(file);
    assert_eq!(file, accounts.join("acct-1").join("host.toml"));

    let text = std::fs::read_to_string(file).expect("host.toml");
    let tables: Vec<&str> = text.split("[[drives]]").skip(1).collect();
    let stores = |name: &str| -> Vec<String> {
        let table = tables
            .iter()
            .find(|table| table.contains(&format!("name = \"{name}\"")))
            .unwrap_or_else(|| panic!("no drive {name} in {text}"));
        table
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("stores"))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(tables.len(), 2, "{text}");
    assert_eq!(
        stores("atlas"),
        [r#"stores = ["flume", "notes", "timber"]"#],
        "{text}"
    );
    assert_eq!(stores("bare"), ["stores = []"], "{text}");

    let written = read_attachment(file)
        .expect("host.toml reads")
        .expect("host.toml");
    for store in ATLAS_STORES {
        assert!(written.syncs(store, "drv-0d4f"), "{store} of atlas syncs");
        assert!(!written.syncs(store, "drv-7a21"), "{store} of bare syncs");
    }
}
