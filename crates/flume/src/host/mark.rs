//! A start's mark, its secret in `FLUME_SECRET`, read off a process of the
//! host: every process a start makes inherits it, so it says whose a
//! process is, whatever its name, its folder or what holds it
//! (every-process-of-a-stages-agent-ends-with-the-agent,
//! an-agent-ends-only-the-processes-it-started). It is read by the secret
//! where flume holds it, and by its digest where a record names the start
//! and holds no secret.

use super::process;
use flume_seams::Secret;
use sha2::{Digest, Sha256};

/// The variable every start carries its secret in, which every process it
/// starts inherits: the start's mark.
pub const MARK: &str = "FLUME_SECRET";

/// The variable that every step of a place's setup carries the place's
/// location in, which every process of the step inherits: the setup's mark.
/// flume host finds by it what an earlier run of it left running.
pub const SETUP: &str = "FLUME_SETUP";

/// What tells a start's mark, its secret or the digest of it, or the mark of
/// the setup of the place at a location.
#[derive(Clone, PartialEq, Eq)]
pub enum Mark {
    Secret(String),
    Digest(String),
    Setup(String),
}

/// The SHA-256 digest of a start's `secret`, whole, in hex: what a record
/// names the start by, giving out no secret.
pub fn digest(secret: &str) -> String {
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Mark {
    /// The mark of the start whose secret is `secret`.
    pub fn of(secret: &Secret) -> Mark {
        Mark::Secret(secret.0.clone())
    }

    /// The variable that holds this mark.
    fn variable(&self) -> &'static str {
        match self {
            Mark::Secret(_) | Mark::Digest(_) => MARK,
            Mark::Setup(_) => SETUP,
        }
    }

    /// Whether `value`, what a process's variable holds, is this mark's.
    fn is(&self, value: &str) -> bool {
        match self {
            Mark::Secret(whole) | Mark::Setup(whole) => value == whole,
            Mark::Digest(kept) => digest(value) == *kept,
        }
    }
}

/// Whether the environment the process `pid` started with carries `mark`;
/// none where it cannot be read, as another user's, one that ended, or one
/// whose environment the system hides, as macOS hides that of a program of
/// its own, its `/bin/sh` and `/bin/zsh` among them.
pub fn carries(pid: u32, mark: &Mark) -> Option<bool> {
    let environment = process::environment(pid).filter(|words| !words.is_empty())?;
    Some(environment.iter().any(|word| {
        word.strip_prefix(mark.variable())
            .and_then(|rest| rest.strip_prefix('='))
            .is_some_and(|value| mark.is(value))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    /// A child given `secret` as its start's, once its own program runs.
    fn child(secret: &str) -> Child {
        let child = Command::new("sleep")
            .arg("30")
            .env(MARK, secret)
            .stdin(Stdio::null())
            .spawn()
            .expect("a child");
        let own = process::executable(std::process::id());
        while process::executable(child.id()) == own {
            std::thread::yield_now();
        }
        child
    }

    #[test]
    fn a_process_is_told_by_its_secrets_digest() {
        let kept = Mark::Digest(digest("the-starts-secret"));
        let given = Mark::of(&Secret("the-starts-secret".into()));
        let mut own = child("the-starts-secret");
        let mut other = child("another-secret");
        let read =
            [&own, &other].map(|child| (carries(child.id(), &kept), carries(child.id(), &given)));
        for child in [&mut own, &mut other] {
            child.kill().expect("the child ended");
            child.wait().expect("the child reaped");
        }
        assert_eq!(read[0], (Some(true), Some(true)), "the start's process");
        assert_eq!(read[1], (Some(false), Some(false)), "another start's");
        assert_eq!(carries(own.id(), &kept), None, "a process that ended");
        assert!(
            !digest("the-starts-secret").contains("the-starts-secret"),
            "the digest gives the secret out"
        );
    }
}
