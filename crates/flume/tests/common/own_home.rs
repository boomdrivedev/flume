//! A home of the test process's own: `HOME` a folder of the process's
//! own under the system's temporary folder, and none of the XDG homes
//! over it, so that each of them is a folder under that home, as a login
//! with none of them set gives them. Whatever the test's own process
//! reads of its host is then none of the host's, through flume's code or
//! a program the process starts in its own environment: the host's
//! configuration and its attachments, flume's state, data and cache,
//! and the user's own files under their home
//! (a-test-reads-no-file-of-its-hosts-home). A command a test runs is
//! given a home of the test's own over it, and keeps its XDG homes under
//! that home where it is given no others.

use std::path::{Path, PathBuf};
use std::sync::{Once, OnceLock};

/// The XDG homes the caller's environment may set, each of which flume
/// reads over `$HOME`.
const XDG_HOMES: [&str; 4] = [
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
];

/// The process's own home, made at its first call.
pub fn own() -> &'static Path {
    static OWN: OnceLock<PathBuf> = OnceLock::new();
    OWN.get_or_init(|| {
        let own = std::env::temp_dir().join(format!("flume-test-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(&own).expect("the test process's own home");
        own.canonicalize()
            .expect("the test process's own home's path")
    })
}

/// Sets the process's own home in its environment once, before any test
/// reads it, and removes the caller's XDG homes; the home goes when the
/// process exits.
pub fn isolate() {
    static ISOLATED: Once = Once::new();
    ISOLATED.call_once(|| {
        for name in XDG_HOMES {
            std::env::remove_var(name);
        }
        std::env::set_var("HOME", own());
        // SAFETY: `atexit` takes a function that takes nothing and returns
        // nothing, which `remove` is, and runs it once at the process's exit.
        unsafe { libc::atexit(remove) };
    });
}

/// Removes the process's own home, at its exit.
extern "C" fn remove() {
    let _ = std::fs::remove_dir_all(own());
}
