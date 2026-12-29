//! The hook that tells a terminal its agent's state, as each terminal's
//! profile gives it for `claude`
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use crate::common::*;
use flume::profiles::terminal::herdr::{Herdr, Server};
use flume::profiles::terminal::printed::Printed;
use flume::profiles::terminal::rex::Rex;
use flume_fakes::FakeTerminalRecords;
use flume_seams::Terminal;
use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

/// The terminal-profiles spec's "herdr's integration stands", "herdr's
/// integration is missing" and "A terminal with no hook". Neither answer
/// of herdr's runs herdr, whose program here is not there.
#[test]
fn herdr_gives_its_session_hook_or_refuses() {
    let scratch = Scratch::new("session-hook");
    let home = scratch.root.join("account's home");
    let env = BTreeMap::from([(
        "CLAUDE_CONFIG_DIR".to_string(),
        home.to_string_lossy().into_owned(),
    )]);
    let records = Arc::new(FakeTerminalRecords::default());
    let herdr = Herdr::new(
        Server::Session("work".into()),
        scratch.root.join("herdr"),
        records.clone(),
    )
    .with_program(scratch.root.join("no-herdr"))
    .with_login(&[]);

    let hook = home.join("hooks/herdr-agent-state.sh");
    let refusal = herdr
        .session_hook("claude", &env)
        .expect_err("a hook that is not there");
    for word in [
        "herdr's hook",
        &hook.to_string_lossy(),
        "herdr integration install claude",
    ] {
        assert!(refusal.contains(word), "names not {word}: {refusal}");
    }

    fs::create_dir_all(hook.parent().expect("a folder")).expect("the hooks' folder");
    fs::write(&hook, "printf '%s' \"$1\"\n").expect("the hook");
    let given = herdr
        .session_hook("claude", &env)
        .expect("the hook stands")
        .expect("herdr has one");
    let ran = std::process::Command::new("sh")
        .args(["-c", &given])
        .output()
        .expect("the hook runs");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "session",
        "{given} runs the hook with `session`"
    );

    let printed = Printed::new("/opt/flume/bin/flume", records.clone());
    let rex = Rex::new(scratch.root.join("rex"), records);
    let none: [&dyn Terminal; 2] = [&printed, &rex];
    for terminal in none {
        assert_eq!(terminal.session_hook("claude", &env), Ok(None));
    }
}
