# Verify

The work at `3b0faff76` meets the change, and the repository's checks pass.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran once, over `3b0faff76`, and exited 0: `passed: 40 tasks (40 replayed)`, `recorded already under their keys for 3b0faff`. Each result was replayed from the record of the same inputs, and none ran afresh. It left out `site:release`, which runs only in `forge`.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 31 of 31 tasks.
- `openspec validate <change> --strict`: valid.

## The specs against the work

This was a reading of the code and of the tests, not a second run.

- The finding of the verification before is mended. The hibernation requirement "A caller hibernates a stage" and design 9 except an agent kept open for its answer from the refusal over an unconfirmed message, `Engine::hibernate_start` does so and says why, and the scenario "A message unconfirmed while the agent is kept open" holds it through to the prompt that the answer resumes.
- I read the core's code for the readings of what is unread, unconfirmed and due, the notice and its line, the channel and its fallback, the times of the repeats, the claims, what a start carries, the resume by a delivery, the wake, the hibernation, the sender told and status. I read Claude Code's inbox channel, its hooks and its reserved setting, and the plugin without its poll. Each reads as its delta gives it.
- I read each scenario of `message_delivery.rs` against its delta, and what this change altered in the engine scenarios of ends, batches, roles, hibernation, a caller's acts, terminal readings, observations, late opens, proposing stages and messages.
- Each test and engine scenario that a delta names in backticks stands in the tree. The scenarios that name no test were matched by title or subject, and those this change left as they were I did not trace assertion by assertion.
- A caller's unforced hibernate is refused over an unread end too, as a settle holds off over one. The requirement says that it hibernates as a settle does, and names the message alone.

## Not run

No gate requires the `check-tools` and `check-live` layers, so neither ran. The tests of the pinned release's inbox, of the draft kept, of the fix's agent at work, of the standing agent under herdr and of the live session were read as present, not seen passing.
