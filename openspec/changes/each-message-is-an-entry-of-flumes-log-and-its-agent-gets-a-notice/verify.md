# Verify

The checks pass at `3b0faff76`, and the verification found work: eight cases that the design does not settle, each now decided. The change is not archived.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran once, over `3b0faff76`, and exited 0: `passed: 40 tasks (40 replayed)`, `recorded already under their keys for 3b0faff`. Each result was replayed from the record of the same inputs, and none ran afresh. It left out `site:release`, which runs only in `forge`. The commits since hold no code, and the checks were not run again over them.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 31 of 31 tasks. The work below has no task yet.
- `openspec validate <change> --strict`: valid.
- `openspec archive`: its result is taken back, since the work below changes the deltas.

## Work to do

The builder read each SHALL sentence of the deltas beside the code and named eight cases that the design does not settle. boomdrive-planner decided them, in these words. The next build mends them all at once.

1. CODE. A send with no answer to a standing agent or to a plain recipient counts as sent, as a send to a place's agent does already (design 6, for the same reason: the line may stand in the pane, and typing it at each settle could repeat it again and again on a busy computer). `ToSession` gains one answer for it, the herdr profile gives that answer where its call got none, and crates/flume-core/src/batch.rs records the hand-over as for `Sent`. Rex's `send_to` gives it only where it can tell that case; where it can not, its spec and code stay as they are. A refused send still records nothing. One scenario and its test for a standing agent, and one for the seam.
2. DELTA AND DESIGN 6. A conversation whose channel is not reached: the code stays. The channel is tried again at each settle, nothing is typed into a person's pane, status says "next settle", and the next session is given the message where the channel is never reached. Design 6 and the delta say this.
3. DELTA. `flume hibernate` unforced is refused over an unread end too, as the code does, naming its key; design 9 and "A caller hibernates a stage" say both.
4. NO CODE. A place whose kind runs sessions side by side: one session that waits on its answer holds back the notices of the others and lifts the refusal of a hibernate for them, and a second fresh start does not carry what the first has claimed. No message is lost, since each waits in the log until it is confirmed. The design names this among its risks, in two sentences, as a limit that a later change takes up. No spec sentence may say otherwise.
5. DELTA. A new start of the address lets go of a claim in flight to the session before it, since that session is over; the sentence that says that a claim holds its delivery out of every later settle excepts it, and a scenario with its test shows it unless one does already.
6. DELTA AND DESIGN. No notice goes to an agent whose hibernation has begun, or while an answer is being handed to it. Both say so, and a scenario with its test shows each unless one does already.
7. DELTA. "whose end hibernates it", for an agent kept open: only where its kind hibernates the stage; otherwise the agent is let go.
8. DELTA. The requirement "A stage that proposes waits on its round where it would end" of the main spec proposing-stages joins this change's delta as a modified requirement: what is unread or unconfirmed at the address holds the round off.

## The specs against the work

This was a reading of the code and of the tests, not a second run. It found nothing beside the eight cases. It had passed over seven of them, and had read the third as covered by "as a settle does".

- The finding of the verification before is mended: "A caller hibernates a stage" and design 9 except an agent kept open for its answer from the refusal over an unconfirmed message, `Engine::hibernate_start` does so, and a scenario holds it.
- I read the core's code for the notice, its times, its claims, a start's prompt, the wake, the hibernation, the sender told and status, and Claude Code's inbox channel, hooks and reserved setting.
- I read each scenario of `message_delivery.rs` against its delta, and what this change altered in the engine scenarios of ends, batches, roles, hibernation, a caller's acts, terminal readings, observations, late opens, proposing stages and messages.
- Each test and engine scenario that a delta names in backticks stands in the tree. The scenarios that name no test were matched by title or subject, and those this change left as they were I did not trace assertion by assertion.

## Not run

No gate requires the `check-tools` and `check-live` layers, so neither ran.
