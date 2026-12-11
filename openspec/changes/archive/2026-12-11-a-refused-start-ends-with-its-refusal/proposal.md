# Proposal

## Why

`herdr-types-only-into-flumes-pane-shell` refuses a herdr start where herdr ran its own shell in the pane, and types nothing there. boomdrive-ops's answer of 2026-12-11 says what that refusal must do for the person who reads it. "The stage ends short at once with that refusal, never at its time limit, and status gives the refusal as the stage's end." Its words "must name the setting and the reload".

The core reads a refused open as the stage never begun at once. It keeps the terminal's words only among the place's failures. The stage's end in status is empty, and the never-begun end that the place's recipients get holds no words. So a person who reads the stage, or the end delivered to them, does not see why the start was refused. The herdr profile's words name `[terminal] shell_mode = "login"`, but not how a running server takes the setting.

## What Changes

- **A refused start ends with its refusal.** Where the terminal refuses a start's open, the core writes the refusal's words as the stage's end, in the same write that reads the stage never begun. Status gives them as the stage's end, and the never-begun end delivered to the place's recipients carries them. This holds for every terminal's refusal.
- **herdr's refusal names the reload.** The herdr profile's words say that herdr ran its own shell in the pane, not flume's pane shell, so flume typed nothing. They tell the person to set `[terminal] shell_mode = "login"` in herdr's configuration and run `herdr server reload-config`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `stage-runs`: a start that the terminal refuses ends never begun at once, its end the terminal's words.
- `terminal-profiles`: herdr's refusal of a pane where herdr ran its own shell names herdr's login mode and its reload.

## Impact

- `crates/flume-core/src/start.rs`: a refused open's words as the stage's end.
- `crates/flume-conformance/src/engine/starts.rs`: a scenario of a start that the terminal refuses.
- `crates/flume/src/profiles/terminal/herdr/mod.rs`: the refusal's words, and the unit test's reading of them.
- `crates/flume/tests/profiles/tools/terminal_herdr.rs`: the tools test's reading of the words.
- No seam change. Rex starts its block's program with no shell and the printed command types nothing, so neither has this fault.
