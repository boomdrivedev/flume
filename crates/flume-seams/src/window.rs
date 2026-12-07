//! The window seam: a window of the host's display running the view's
//! command under a title.

use crate::ViewCommand;
use serde::{Deserialize, Serialize};

/// show: a window running the command under the title, the command for
/// a person to run when the host shows no window, or a refusal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowShown {
    Opened,
    Printed { line: String },
    Refused { reason: String },
}

/// The window seam, bound for each stream by its terminal app. Show opens
/// at most one window at each asking, runs nothing in it but the command
/// it is given, and answers within a bound that the profile states.
pub trait Window: Send + Sync {
    /// A window running `command` under `title`, whatever title the
    /// command sets, handed to the display so that it is the person's
    /// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
    /// Or, when the host shows no window, the line that a person runs.
    fn show(&self, command: &ViewCommand, title: &str) -> WindowShown;
}
