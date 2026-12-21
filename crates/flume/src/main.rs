//! flume's binary: each command builds the core over the profiles built
//! in, asks it one act and prints its answer for a person or as JSON with
//! `--json`, the one form every surface gives
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! The commands are under `src/commands/`.

use flume::{commands, profiles};
use std::process::ExitCode;

fn main() -> ExitCode {
    let build: commands::BuildOver = std::sync::Arc::new(profiles::core);
    commands::run_built(std::env::args_os(), &commands::process_env, &build).exit()
}

/// The test process's own home, the one the tests under `tests/` hold.
#[cfg(test)]
#[path = "../tests/common/own_home.rs"]
mod own_home;

#[cfg(test)]
mod tests {
    use flume::host::config::HostConfig;
    use flume::profiles::{core_over, BuiltIn};
    use flume_core::Answer;

    #[test]
    fn the_answer_is_written_as_json_and_read_back() {
        // The core's host reads the host's attachments under the process's
        // home, which is the process's own.
        super::own_home::isolate();
        let state = std::env::temp_dir().join(format!("flume-main-{}", std::process::id()));
        let calls = flume::profiles::direct(&state).expect("the test's child call");
        let core = core_over(&state, HostConfig::default(), None, BuiltIn::new(calls))
            .expect("the core over an empty state directory");
        let answer = core.status(None);
        let _ = std::fs::remove_dir_all(&state);
        let back: Answer = serde_json::from_str(&answer.to_json()).expect("an answer's JSON");
        assert_eq!(back, answer);
    }

    #[test]
    fn profiles_holds_one_marker_per_seam() {
        let source = include_str!("profiles.rs");
        for seam in [
            "place",
            "kinds",
            "change",
            "agent",
            "terminal",
            "merge queue",
            "store",
            "window",
        ] {
            let marker = format!("// ---- the {seam} seam's profiles: a profile unit appends its module line below ----");
            assert_eq!(
                source.matches(&marker).count(),
                1,
                "the {seam} seam's marker"
            );
        }
    }
}
