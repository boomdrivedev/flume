# Verify report

Head read: `5e810f5170`. Outcome: **the change goes back to its apply stage**, and is not archived.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/flume-writes-the-stable-sets-versions`, run once | **Failed**: `failed: flume:test`, then `recorded already under their keys for 5e810f5`. No other task failed. |
| `openspec instructions apply --json` | `all_done`, 29 of 29 tasks |
| `openspec validate --strict` | valid |

sluice's verdict on `flume:test` is red, but the output that it printed names no failing test: each of the 16 test results of `flume:test` in it reads `ok`, `a_v2_drives_and_the_v8_drives_after_it_are_one_write` and `claude_code_says_why_its_inbox_is_not_reached` among them. The task is printed as cached. The planner says that those two failed once under load and are with boomdrive-ops. That the recorded red is that failure is likely and was not confirmed. The suite was not run again.

## Found work

Findings 1 and 2 were read in the code. No test was written or run for them.

### 1. A start refused whole can lose the conversation it was to carry

`Engine::leave_due` (`crates/flume-core/src/start.rs:1490`) makes the stage not reached from any state but waiting for room. Three acts first write a wait for room that holds what the start carries, and do not read whether that write was made. Where the store refuses `v3.RoomWaitBegan`, that write is not made, so the start that follows knows nothing of it. Where the store refuses `v8.StageStarted` too, `leave_due` replaces the state that still told of it, and the next settle starts a fresh agent through `start_again` (or `step_session`), which passes the stage's `untaken` words alone.

| Act | What is lost |
|---|---|
| A retry of a conversation reported lost (`acts.rs`, the write before `start_stage` in the retry) | `carry` of the lost start. The stage reads not reached, so `carries_lost` is false for a later retry too. Before this change the stage stayed lost, and a second retry carried it. |
| A retry beside an agent left in its pane (the same write) | `left`. `left_holds` reads it from the wait alone, so the settle opens an agent beside the one that stands. |
| A start after an agent stopped at its account's limit (`spent.rs:260`), and after an unsettled or uncarried start (`unsettled.rs:123`, `uncarried.rs:162`) | `carry`, and flume's words for the fresh agent, which are not in `untaken`. |

This breaks `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages` and, for the second row, `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`. A resume of a hibernated stage is safe: `resume_stage` starts nothing where its write was refused.

Wanted: the stage keeps what its start carries through a refusal of both events, with a scenario for each row.

### 2. No test reads a place while its current stage stands not reached

The one scenario of design decision 9, `a_start_whose_wait_the_store_refuses`, reads the stage's state, the store's waits, the agents opened, and the settle that starts it. By reading, each reader answers as follows:

| Reader | Answer in the state | Test in the state |
|---|---|---|
| Status, its line and its clues | The stage's name, `not reached`; no wait on the caller | The stage's state alone |
| What is pending | `Nothing`, so the watch settles it | None: the scenario settles the place by name |
| Retry | Starts the stage, but see finding 1 for what it carries | None |
| Hold | Taken; the state stays not reached until the next settle puts it on hold | None |
| Drop | Ends the place; no agent runs | None |
| Stop | Refused: no live agent | None |
| Hibernate, resume | Refused: no live agent, and nothing hibernates | None |
| Stall | None, since the place waits on no caller | None |
| A statechart's step | `step_session` starts the session again | Yes |
| The room's count | Counts neither an agent nor a wait | None |

Wanted: a test for each row that has none.

### 3. No test holds a place of the older forms through its next acts

No test launches a place by `v1.PlaceLaunched` with runs of `v1.StageStarted` and then takes it through its next start, run count, wait for room, change of priority and end on one store.

- `a_stages_runs_fold_across_versions_one_and_eight` (`crates/flume-events/tests/places.rs`) holds the launch, the start and the run count, in the fold and the guard alone.
- `the_tables_give_what_the_events_mean` (`crates/flume/tests/profiles/drive_livestore.rs`) commits both forms to one store, but gives its starts of version 8, its wait and its change of priority to a place launched by version 3.
- No scenario of the engine seeds a `v1.PlaceLaunched`.

By reading, the fold and the tables take each of these events for such a place. Wanted: one test over the profile's tables, and one engine scenario.

### 4. One scenario of `seam-fakes` names the older start

`openspec/specs/seam-fakes/spec.md`, "An event its schema refuses", says that the fake names `v1.StageStarted`. Its test, `the_fake_drive_store_refuses_an_event_its_schema_refuses`, now commits and expects `v8.StageStarted`. The change's delta leaves the scenario out, so the archive would keep the old name. Wanted: the scenario in the delta.

## One run, by reading

No test runs an act's start and a settle at one moment in the new state. The code gives one run:

- Each claim is made under the host's room lock (`start_stage`), and its write is a compare-and-set. The second claim finds the first's live start through `holding`, and answers `Holds`.
- The store takes a run of a number that it holds as a repeat.
- `fix_round` sets `current` in the write that records the words on the stage as `sent_back`. A settle that starts the stage first gives those words (`fresh_words`), and the round's own start then answers `Holds`. The scenario covers the round in sequence: its run 2, with the merge queue's words.

## Tests taken out

Compared with main at `86304af649` and with the merge `bc8663d5a0`; the two lists are the same.

| Test | What holds its case now |
|---|---|
| `a_store_of_versions_one_and_two` | Its requirement is removed. Its wait, change of priority and start are held by `a_wait_that_ends_in_a_start` and `a_priority_raised`, on a store of every version. |
| `a_store_that_speaks_versions_one_and_two` | `a_store_that_speaks_every_version_but_four` |
| `each_version_the_crate_gives_is_marked_stable` | Its requirement is removed: flume reads no mark. |

The seam's scenario `a store speaks the versions it was opened with` no longer has the LiveStore profile refuse a version it does not speak, since the profile opens no such store. The fake's refusal is held by `the_fake_drive_store_speaks_the_versions_a_test_gives_it`. The other functions gone are helpers.

## The change's own requirements

Each requirement and scenario of the twelve delta specs was compared with the code and its named test. Each named test exists and holds what its scenario says, and no other gap was found. The scenario "A start whose wait the store refuses too" is met for the three acts it names; finding 1 is in the acts it does not name, though its requirement says "whichever act started the stage".
