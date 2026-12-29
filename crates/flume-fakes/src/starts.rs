use flume_seams::{Prompt, StartHeld};

/// Turns `start` back to one whose agent has not begun: all that its
/// prompt's receipt and its agent's first word gave it goes, and what it was
/// opened with stays. A test that needs a stage still starting changes its
/// start by this alone, so a fact that an agent's beginning gives a start is
/// taken back here, in one place.
pub fn not_begun(start: &mut StartHeld) {
    start.prompt = Prompt {
        text: std::mem::take(&mut start.prompt.text),
        carried: start.prompt.carried,
        ..Prompt::default()
    };
    start.record = None;
    start.begun_at = None;
    start.inbox = None;
    start.dialog = None;
    start.observed = None;
}
