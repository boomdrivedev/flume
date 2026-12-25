# Verify report

Head read: `100ec96d32`. Outcome: **the work holds, and the change is archived.** One scenario's words differ from its test, below; it loses no work and opens no second agent.

This is the second check. It reads the four findings of the first (`63376d18af`, on `5e810f5170`) and what changed since. What the first check passed was not all read again.

## Checks

| Check | Outcome |
|---|---|
| The gate's checks on `100ec96d32` | **Passed**, from sluice's record: `sluice status` gives this place's last result as `passed on 100ec96, recorded`, last run 2026-12-25T07:48:47Z. This stage took that record. The run it had queued itself never started a check, and was stopped. `site:release` runs in the pool `forge` alone. |
| `openspec instructions apply --json` | `all_done`, 34 of 34 tasks |
| `openspec validate --strict` | valid |
| `openspec archive`, rehearsed on a copy outside the place | applied, with no refusal |

No single test was run by this stage: each test named below was read, and its passing rests on that record.

## What changed since the first check

Three commits: `915a90a753` (nine files of `flume-core`), `0fe1a338b4` (the scenarios, the fake's `write_as_earlier`, one profile test) and `100ec96d32` (design, three delta specs, tasks). Every change in them serves one of the four findings.

## The four findings

| Finding | Mended by | Held by |
|---|---|---|
| 1. A start refused whole loses its conversation | `Engine::wait_or_due` and `due_words` in `start.rs`; `carries_lost` and `left_agent` read a stage not reached too | Three scenarios of the drive store: a lost conversation's retry, a retry beside a left agent, and a start after a spent, an uncarried and an unsettled one |
| 2. No test reads a stage that stands not reached | The table `READERS` in `drive_store.rs` | Ten rows, one a reader; a statechart's step stays with `a_start_whose_wait_the_store_refuses` |
| 3. No test takes a place of the older forms on | `a_place_of_the_older_forms` over the fakes, `a_place_of_the_older_forms_takes_its_next_acts` over the tables | Both |
| 4. `seam-fakes` names the older start | The delta gives the scenario with `v8.StageStarted` | `the_fake_drive_store_refuses_an_event_its_schema_refuses` |

## `Engine::wait_or_due`, by reading

`update_or_why` gives `decide` a fresh copy of the held state on each run, and writes nothing where the store refuses. So the second run starts from the state that the first did, and nothing of the first is left. The store takes a write's events in one batch or none, so an end of a run in the refused batch is committed once, with the second write.

| Caller | The second run | Counts | Order of the queue |
|---|---|---|---|
| `acts.rs`, a retry | The same stage by `index`, from values read before the first run; the later stages and the submission's flags are set to constants | Adds to nothing | Taken once, before both |
| `spent.rs` | The stage that holds the same start (`index_of`), with the same carry and words | Adds to nothing | Taken once, before both |
| `uncarried.rs` | As `spent.rs` | Adds to nothing | Taken once, before both |
| `unsettled.rs` | As `spent.rs` | Adds to nothing | Taken once, before both |

`next_order` reserves nothing: it is one past the greatest order of the stages that wait. A stage not reached is not in the queue, so the order in its kept `room` holds no turn, and a later wait takes a new one.

Where the store refuses the second write as well, for an end of a run in it, nothing is written and the stage stands as before the act.

## Acts on a stage not reached that keeps its `room`, by reading

| Act | What becomes of the `room` |
|---|---|
| Hold | The hold is taken and the next settle puts the stage on hold and clears `room` (`start_again`). A retry before that settle still carries the lost conversation; one after it starts afresh, as after a hold on a stage that waits for room. An agent left in its pane is still waited beside, since `left_beside` reads the stage's end. |
| Drop | The place is over, and only a live place's stage is started. The record can keep `room`, and no start reads it. |
| Fix round | `fix_round` clears it on its target and every later stage. |
| Second retry | `end_wait` clears it on every stage of a simple kind's place, and on the session named of a statechart's. The retry then writes its own: a lost conversation and a left agent are read before the clear and carried again; after a spent, an unsettled or an uncarried start it carries none, as a retry of a waiting stage does. |
| The start itself | The claim clears it with the start it writes. |

## Smaller, not sent back

1. **A scenario says more than its test does.** `drive-store-profile`, "Launch and end events of a store of local", says that `the_profile_reads_its_launch_and_end_events_after_a_number` commits a place's `v1.PlaceLaunched` and a second place's `v3.PlaceLaunched`. The test makes both with `launch_of`, so both are `v3.PlaceLaunched`. `LAUNCH_AND_END_EVENTS` names version 1's launch, so by reading the profile still gives it, but this test does not show it. The archived spec keeps the wording. To mend: commit the first launch in version 1's form, as `a_place_of_the_older_forms_takes_its_next_acts` does.
2. **A hold on a statechart's session that stands not reached is not read before its start.** The act takes the hold, and `step_session` starts the session without reading holds, where a simple kind's `start_again` reads them. It needs the store to refuse a session's start and its wait, and a hold put before the next settle. The agent that starts is the session's one agent, so no work is lost and no second agent opens. No test was run for it.
