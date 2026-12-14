//! A stand-in for the merge queue's resident on a scratch socket, which
//! says its hello, logs each ask, and answers the host's fetcher's head
//! ask, `refresh`, from the host's clone as its copy holds it, read in the
//! test's own process with no git process and no call to a remote
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names).

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The stand-in, serving until the test ends.
pub struct RefreshHost {
    asks: Arc<Mutex<Vec<Value>>>,
}

impl RefreshHost {
    /// The stand-in serving on `socket`, its hello naming `version`.
    pub fn serve(socket: &Path, version: &str) -> RefreshHost {
        if let Some(folder) = socket.parent() {
            std::fs::create_dir_all(folder).expect("the stand-in's folder");
        }
        let listener = UnixListener::bind(socket)
            .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
        let hello = json!({ "version": version, "pid": 1, "since": "now" });
        let asks = Arc::new(Mutex::new(vec![]));
        let logged = asks.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { return };
                let Ok(mut writer) = stream.try_clone() else {
                    continue;
                };
                let mut lines = BufReader::new(stream).lines();
                let _hello = lines.next();
                let _ = writeln!(writer, "{hello}");
                let Some(Ok(line)) = lines.next() else {
                    continue;
                };
                let Ok(ask) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                logged.lock().expect("the asks").push(ask.clone());
                let _ = writeln!(writer, "{}", answer(&ask));
            }
        });
        RefreshHost { asks }
    }

    /// Each ask logged after a hello, in order.
    pub fn asks(&self) -> Vec<Value> {
        self.asks.lock().expect("the asks").clone()
    }
}

/// The answer to `ask`: a `refresh` of a branch on a remote answered from
/// the copy, exiting 0 at the copy's revision, 1 where the copy holds no
/// such branch and 2 where the repository has no such remote; a refresh
/// of a remote alone answered exiting 0; any other ask refused.
fn answer(ask: &Value) -> Value {
    if ask["ask"].as_str() != Some("refresh") {
        return json!({ "error": "the stand-in answers refresh alone" });
    }
    let folder = ask["folder"].as_str().unwrap_or_default();
    let remote = ask["remote"].as_str().unwrap_or_default();
    let reader = flume::git::Reader::at(folder);
    let named = reader
        .remotes()
        .is_ok_and(|remotes| remotes.iter().any(|name| name == remote));
    let (code, revision) = match (named, ask["branch"].as_str()) {
        (false, _) => (2, None),
        (true, None) => (0, None),
        (true, Some(branch)) => {
            match reader.reference(&format!("refs/remotes/{remote}/{branch}")) {
                Ok(Some(revision)) => (0, Some(revision)),
                _ => (1, None),
            }
        }
    };
    let document = json!({
        "branch": ask["branch"],
        "remote": remote,
        "revision": revision,
        "began": "2026-12-12T10:00:00Z",
        "ended": "2026-12-12T10:00:00Z",
        "refused": null,
    });
    json!({ "output": { "code": code, "stdout": document.to_string(), "stderr": [] } })
}
