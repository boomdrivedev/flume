//! The Codex that `devenv.nix` pins takes what flume gives it to turn the
//! notes it saves by itself on and off: its feature and both of its keys,
//! over a configuration that says the opposite. Each run lists the features
//! of a scratch home, so none starts a session or reads an account
//! (tools-at-their-pinned-versions).

use crate::common::Scratch;
use flume::profiles::agent::claude::wrapper;
use flume::profiles::agent::programs::entry;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The Codex on `PATH`, which must be the one `devenv.nix` pins.
fn pinned() -> PathBuf {
    let nix = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../devenv.nix");
    let nix = std::fs::read_to_string(nix).expect("devenv.nix");
    let version = nix
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("codexVersion = \"")?
                .split('"')
                .next()
        })
        .expect("devenv.nix pins Codex's version");
    let path = std::env::var("PATH").unwrap_or_default();
    let found = wrapper::located("codex", &path).expect("a codex on PATH: run in the devenv shell");
    let found = found.canonicalize().expect("codex's own path");
    assert!(
        found
            .to_string_lossy()
            .contains(&format!("-codex-{version}/")),
        "the first codex on PATH, {}, is not the pinned {version}: run in the devenv shell",
        found.display()
    );
    found
}

/// The agent-programs spec's scenario "The pinned release takes them".
#[test]
fn the_pinned_codex_takes_both_keys() {
    let codex = pinned();
    let scratch = Scratch::new("codex-memories");
    let features = |config: &str, args: &[&str]| -> Output {
        std::fs::write(scratch.path("config.toml"), config).expect("the configuration");
        Command::new(&codex)
            .args(args)
            .args(["features", "list"])
            .env_clear()
            .env("HOME", &scratch.root)
            .env("CODEX_HOME", &scratch.root)
            .output()
            .expect("codex runs")
    };
    let switch = entry("codex")
        .and_then(|codex| codex.memories)
        .expect("codex's way");
    for (args, given) in [(switch.on, true), (switch.off, false)] {
        let opposite = !given;
        let config = format!(
            "[features]\nmemories = {opposite}\n\n[memories]\nuse_memories = {opposite}\ngenerate_memories = {opposite}\n"
        );
        let listed = features(&config, args);
        let text = String::from_utf8_lossy(&listed.stdout).into_owned();
        assert!(
            listed.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&listed.stderr)
        );
        let read = text
            .lines()
            .find(|line| line.split_whitespace().next() == Some("memories"))
            .and_then(|line| line.split_whitespace().last())
            .map(str::to_string);
        assert_eq!(read, Some(given.to_string()), "{args:?}: {text}");
    }
    for key in ["memories.use_memories", "memories.generate_memories"] {
        assert!(
            switch.on.iter().any(|arg| arg.starts_with(key)),
            "{key} is passed"
        );
        let refused = features("", &["-c", &format!("{key}=\"words\"")]);
        let words = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(!refused.status.success(), "{key} took words");
        assert!(words.contains(key), "{words}");
    }
}
