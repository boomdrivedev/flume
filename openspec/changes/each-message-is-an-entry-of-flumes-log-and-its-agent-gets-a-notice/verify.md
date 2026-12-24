# Verify

The work falls short of one requirement at `01e70f78a`: an unforced `flume hibernate` of an agent kept open for its answer is not refused over an unconfirmed message. The checks pass. The change is not archived.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran once, over `01e70f78a`, and exited 0: `passed: 40 tasks (40 replayed)`, `recorded already under their keys for 01e70f7`. Each result was replayed from the record of the same inputs, and none ran afresh.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 29 of 29 tasks.
- `openspec validate <change> --strict`: valid.
- `openspec archive`: not run.

## What falls short

**hibernation, "A caller hibernates a stage"**:

> it SHALL be refused [...] and refused unforced while a message at its address is unconfirmed or an answer is being handed to the agent

Design 9 says the same: "`flume hibernate` unforced is refused naming the message."

`Engine::hibernate_start` in `crates/flume-core/src/hibernate.rs:419` looks for what waits at the address only where `waits_on_answer` gives none. `due`, in the same file, takes a stage ended short whose agent is kept open for its answer. So a caller's unforced `flume hibernate` of such an agent, once it is quiet, ends it with a message at its address unconfirmed and names no message.

This was read from the code, not run. No scenario covers it: "A message unconfirmed" and the caller's refusals in `hibernation.rs` message a running talk, and "Kept open for an answer" is a settle's hibernation at the end of the time.

The code's comment gives a reason, that an agent kept open is told of nothing and that no message lengthens its time. That rule is about the end of the time kept open. The settle's close at that time goes by `open_sessions.rs` and does not pass through this step, so it does not need the exception. The exception reaches a caller's act alone.

Either the caller's unforced act is refused there too, or the requirement and design 9 say that an agent kept open for its answer is excepted. Either needs a scenario of a caller's unforced hibernate of an agent kept open, a message at its address unconfirmed.

## The specs against the work

This was a reading of the code and of the tests, not a second run.

- The finding of the verification before is mended: the end-delivery requirements and design 6 say that a send with no answer counts as sent and a refused one records nothing, `Engine::post` does so, and a scenario holds each.
- Every test and engine scenario that a delta names in backticks stands in the tree.
- I read each scenario of `message_delivery.rs` against its delta, and its assertions hold what the delta states. I read what this change altered in the other engine scenarios, and matched the rest of the scenarios that name no test by title or subject, without tracing each one's assertions.
- Beside the finding, the core's readings, the notice and its line, the channel and its fallback, the repeats' times, what a start carries, the wake, the sender told, status, the inbox channel and the reserved setting read as the deltas give them.
- The `check-tools` and `check-live` layers were not run, as no gate requires them. So the tests of the pinned release's inbox, of the draft kept, of the fix's agent at work, of the standing agent under herdr and of the live session were not run.
