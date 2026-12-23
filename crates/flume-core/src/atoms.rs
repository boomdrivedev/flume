//! The names flume binds for a statechart kind: its two templates, the
//! stage template `stage@1.toml` and the command template
//! `command@1.toml`, its one rule, the evidence a kind may read, and the
//! templates' effect, its proof and their ends, each served or performed
//! through one seam's operation or git's history
//! (each-atom-is-bound-to-one-operation-of-one-seam). A kind naming any
//! other is refused.

/// The stage template's text, `stage@1.toml`, read only through the kinds
/// seam.
pub const STAGE_TEMPLATE: &str = include_str!("stage@1.toml");

/// The command template's text, `command@1.toml`, read only through the
/// kinds seam.
pub const COMMAND_TEMPLATE: &str = include_str!("command@1.toml");

/// The text of both templates flume binds, the stage template's and then
/// the command template's, which a new place holds and the kinds seam
/// reads back at each tick; a place held before flume bound `command`
/// holds the stage template's alone.
pub const TEMPLATES: &str = concat!(
    include_str!("stage@1.toml"),
    "\n",
    include_str!("command@1.toml")
);

/// The stage template, by the name a state's `machine` gives it.
pub const TEMPLATE: &str = "stage";

/// The command template, by the name a state's `machine` gives it: a
/// state that runs it is a command stage
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
pub const COMMAND: &str = "command";

/// Each template's one region, under each stage's path.
pub const TEMPLATE_REGION: &str = "run";

/// The stage template's one rule: a session for each file of the place's
/// branch at the settle's head its pattern matches.
pub const EVERY_FILE: &str = "every-file";

/// When a region entered the state it holds, read from the held state.
pub const REGION_ENTERED: &str = "region.entered";

/// The outcome of the place's newest submission, as flume confirmed it.
pub const PLACE_SUBMISSION: &str = "place.submission";

/// How many times flume submitted the place.
pub const PLACE_SUBMISSIONS: &str = "place.submissions";

/// The exit of a command stage's run, an integer, read from the held
/// state by the transitions of the state that runs it once the run ended
/// with an exit recorded. Its kind gives each exit its meaning
/// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
pub const STAGE_EXIT: &str = "stage.exit";

/// The evidence a kind may read.
pub const KIND_EVIDENCE: [&str; 4] = [
    REGION_ENTERED,
    PLACE_SUBMISSION,
    PLACE_SUBMISSIONS,
    STAGE_EXIT,
];

/// The stage template's effect: its stage's sessions written into the
/// place's held state.
pub const START_SESSIONS: &str = "start_sessions";

/// The evidence that proves [`START_SESSIONS`]: the stage's entry
/// recorded.
pub const STAGE_STARTED: &str = "stage.started";

/// Its stage's end, as the held state records its sessions' ends.
pub const STAGE_END: &str = "stage.end";

/// The stage template's evidence.
pub const TEMPLATE_EVIDENCE: [&str; 2] = [STAGE_STARTED, STAGE_END];

/// The stage template's state while its sessions work.
pub const WORKING: &str = "working";

/// The ends `stage.end` reads, each a final state of the template.
pub const PASSED: &str = "passed";
/// A stage sent back.
pub const SENT_BACK: &str = "sent-back";
/// A stage stopped.
pub const STOPPED: &str = "stopped";
/// A command stage whose run failed, which its kind takes on
/// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
pub const FAILED: &str = "failed";
