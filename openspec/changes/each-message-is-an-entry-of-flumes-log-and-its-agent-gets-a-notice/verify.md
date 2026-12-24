# Verify

The work falls short of one requirement at `7d60ae2cf`: a notice whose send the terminal never answered is recorded handed over. The checks pass. The change is not archived.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran once, over `7d60ae2cf`, and exited 0: `passed: 40 tasks (40 replayed)`, `recorded already under their keys for 7d60ae2`. Each result was replayed from sluice's record of the same inputs, and none ran afresh. `conformance:test` and `flume:test`, which failed at the verification before, are among them.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 28 of 28 tasks.
- `openspec validate <change> --strict`: valid.
- `openspec archive`: not run.

## What falls short

**end-delivery, "A notice's hand-over waits on its send's answer"**:

> A notice's hand-over SHALL be recorded only once the program's channel took it or the terminal answered its send sent.

"A notice is never sent into a question or left typed" says the same, that a notice counts handed over "on the terminal's answer sent", and design 6 that "The hand-over is recorded on `Sent`".

`Engine::post` in `crates/flume-core/src/batch.rs:657` takes `Sent::Sent | Sent::Unknown { .. }` alike as sent. `Engine::tell` then records each delivery handed by `notice` and writes the times of the notices, though the terminal gave no answer and may have typed nothing. herdr's plain send gives `Unknown` where `agent prompt` has no answer within its bound (`crates/flume/src/profiles/terminal/herdr/mod.rs:3082`), so a busy host reaches it. Status then gives the message noticed, and the agent is told again after ten minutes at the earliest.

It concerns a notice typed by a place's own start alone, for a program with no channel or a channel not reached. `send_to`, which types a standing agent's notice and a plain recipient's, has no such answer. No delta and no design text names the case, and I found no test of it.

The code's comment gives a reason, that the line may have been typed and a repeat covers one that was not. If that is the behavior wanted, the two requirements and design 6 have to say it. Otherwise the code has to record nothing. Either needs a scenario that scripts the unanswered send.

## The specs against the work

This was a reading of the code and of the tests, not a second run.

- Every test and engine scenario that a delta names in backticks stands in the tree. I matched the scenarios that name no test by title or by subject, and did not trace each one's assertions.
- I read each scenario of `message_delivery.rs` against its delta, and its assertions hold what the delta states. "A repeat already posted", which had no test at the verification before, has one now.
- Beside the finding, the core's readings, the repeats' times, what a start carries, hibernation, the sender told, status, the inbox channel and the reserved setting read as the deltas give them.
- The `check-tools` and `check-live` layers were not run, as no gate requires them. So the tests of the pinned release's inbox, of the draft kept, of the fix's agent at work, of the standing agent under herdr and of the live session were not run.
