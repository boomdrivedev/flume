//! A stand-in sluice host that says nothing past its hello, for the tests of
//! what flume host does while its merge queue is silent
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use flume::profiles::merge_queue::sluice::subscription;
use serde_json::Value;
use std::io::{BufRead as _, Write as _};
use std::path::Path;

/// The merge-queue profile that asks the stand-in, as a binding names it.
pub const PROFILE: &str = "sluice";

/// The variable that names the folder of the stand-in's socket.
pub use subscription::USER_SCRATCH;

/// A stand-in sluice host, its state under `state`, the test's
/// `XDG_STATE_HOME`, and its socket in `user`, that answers each hello and
/// no ask, and keeps every connection: each ask it holds, as it reads it.
pub fn serve(state: &Path, user: &Path) -> std::sync::mpsc::Receiver<Value> {
    std::fs::create_dir_all(state.join("sluice")).expect("sluice's state folder");
    let socket = subscription::socket_from(|name| match name {
        "XDG_STATE_HOME" => Some(state.as_os_str().to_owned()),
        USER_SCRATCH => Some(user.as_os_str().to_owned()),
        _ => None,
    })
    .expect("its socket");
    let listener = std::os::unix::net::UnixListener::bind(&socket)
        .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
    let (holds, held) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let holds = holds.clone();
            std::thread::spawn(move || {
                let mut writer = stream.try_clone().expect("the connection");
                let mut lines = std::io::BufReader::new(stream).lines();
                let _hello = lines.next();
                let hello = serde_json::json!({ "version": "0.129.0", "pid": 1, "since": "now" });
                let _ = writeln!(writer, "{hello}");
                while let Some(Ok(line)) = lines.next() {
                    let _ = holds.send(serde_json::from_str(&line).expect("an ask"));
                }
            });
        }
    });
    held
}
