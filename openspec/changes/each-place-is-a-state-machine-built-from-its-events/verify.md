# Verify

This report checks the change at `ea573e3b`, on `change/each-place-is-a-state-machine-built-from-its-events`, cut from `main` at `644664f1`.

**Verdict.** The work falls short, so the change is not archived.

- The whole checks fail on two tasks.
- One of the two is `root:changes`: two specs that this change writes fail `openspec validate --strict`, so the change would not archive.
- Some requirements of the deltas and of the design are not met. The sections below name each one. The change goes back to its code stage with these findings.

## The whole checks

`sluice exec main` ran once on the branch as it stood. It exited 1, with `failed: flume:test, root:changes`.

- **`root:changes`**: "each-place-is-a-state-machine-built-from-its-events would not archive cleanly". Two specs that the change writes fail `openspec validate --strict` on "Requirement text is very long (>500 characters)":
  - `command-line`, requirements[33], the requirement "store asks flume host for flume's store" (595 characters in the delta);
  - `host-module`, requirements[1], the requirement "The file is one user's, and flume host is that user's service" (592 characters in the delta).
- **`flume:test`**: `a_collector_that_never_answers_holds_no_answer` (`crates/flume/tests/telemetry.rs:416`) panicked with "a signal went before the answer". The design says that flume host holds an act's signals apart and sends them once the command has its answer.

Every other task passed:

| Task | Result |
|---|---|
| `events:test` | passed |
| `seams:test` | 148 passed |
| `fakes:test` | 72 passed |
| `core:test` | 88 passed |
| `conformance:test` | every test passed, `no_tool_is_named_outside_a_profile` among them |
| `flume:tools` | 152 passed, the walkthroughs among them |
| `flume:test` | every other test target passed |
| `nix:test`, `site:build`, `plugin-claude:validate`, the root's format, layers and hooks | passed |

sluice recorded 37 results under their keys for `ea573e3`. Its sandbox refused name lookups by `curl` and `ssh`, and writes to `~/.zsh_history`, and these failed no task.

## OpenSpec

- `openspec instructions apply --change each-place-is-a-state-machine-built-from-its-events --json`: `all_done`. Every task is ticked.
- `openspec validate each-place-is-a-state-machine-built-from-its-events --strict`: valid. The change is valid, but two of the specs it writes are not (see `root:changes` above).
- The claims that design.md names are in Boom, proposed and not yet accepted.
  - The code stage also proposed three new decisions: `a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`, `a-readiness-runs-beside-its-places-task` and `version-one-writes-flumes-own-enums-by-their-name-in-is`.

Ticked tasks do not mean the work is done. 10.3, 10.4, 10.5, 10.9, 10.11, 10.14 and 10.16 are ticked, but the sections below show that each still falls short.

## What holds

This stage and its reviewers read the code against the deltas and the design. These hold:

- **Each event holds its own facts.**
  - `Parts`, `Parts::whole`, `decide_as`, `commit_decided` and the catch-all `AgentRead` are gone.
  - `machine::decide` gives a request's event from the state and the request (`crates/flume-core/src/machine/mod.rs:215`).
  - `meaning` gives each event its meaning by its name, for the fold and for the LiveStore materializers alike (`crates/flume-seams/src/meaning.rs`, `crates/flume/src/profiles/drive/livestore.rs:658`).
- **Version 1 is closed.** No property is open, and the generated Rust holds no `serde_json::Value`.
- **The branch's revision.** `BranchOpened {revision}` carries it, and its meaning sets it.
- **Hooks do not wait on the place's task.**
  - A hook waits at most 15 seconds.
  - Acks, and every hook but `deliver`, run beside the place's task.
  - `hand` is an effect that runs beside the task.
  - A round of settles runs each place's settle in that place's task.
- **`run_effect` commits nothing.** A wait under flume host commits nothing. Another place's make and its start's open run in that place's task.
- **The runtime.** Every tokio test is on a paused current-thread runtime.
- **The state folder, and each effect's token.** The state folder writes its files through `tempfile`, and each effect's task holds a child token.
- **The flume host start.** A bare install's command starts flume host under `host.start.lock`, and `[host] managed = true` refuses. The modules set `[host] managed`. Their tests hold the scenarios of `command-line`, `host-configuration` and `host-module`.
- **The scenarios.** 59 of the 64 scenarios of the other deltas have a test that asserts what the scenario says.

## Findings for the code stage

### Two specs the change writes fail strict validation

This is the failing `root:changes`. The delta requirement "store asks flume host for flume's store" of `command-line` and "The file is one user's, and flume host is that user's service" of `host-module` are each over 500 characters.

- **Fix:** move the examples and edge cases of each into its scenarios, or split it into requirements that each state one behaviour, until `sluice exec main -- moon run root:changes` passes.

### A signal is sent before the command has its answer

This is the failing `a_collector_that_never_answers_holds_no_answer`.

- **The rule:** `flumes-telemetry-goes-only-where-the-hosts-managed-layer-says`, and the design's section on the engine over the drive store. flume host sends an act's signals only once the command has its answer.
- **What happens:** a launch's first signal reached the collector before the command printed `"launched"`.
- **Fix:** hold every signal of an act, including those of the reaction and of the effects that the act's commit wakes, until the act's answer line is written.

### Two kinds of side effect are not run again after a restart, and a make is undone

This breaks the `place-machine` requirement "Each side effect runs once across restarts", and the design's table of how each effect is run again.

- **Show and open-branch:** `Engine::run_effect` fails an open `show` and an open `open-branch` with "flume stopped before its … ended, and runs it again at no restart" (`crates/flume-core/src/machine/mod.rs:648-654`). The table says the clues are shown again, and the merge queue's open takes a branch that stands as made.
- **An open make is undone:**
  - `react` runs `settle_place` before `run_in_task`. The settle's step undoes a `Making` place whose `by` is not alive (`crates/flume-core/src/settle.rs:466`). After a restart, `by` names the old flume host's command, so the make is undone, not run again.
  - Its `EffectBegun` then gets no outcome: `remove_place` commits `PlaceRemoved` with no effect key (`crates/flume-core/src/held.rs:672`).
  - The undo's own removals run with no `EffectBegun`.
  - The same holds for an open `open-branch` and for a standing role's make.
- **A standing role's make is not safe to repeat.** `make_checkouts` is refused with `LocationExists` where anything stands at the location (`crates/flume-seams/src/place.rs:156-160`, from `standing_role.rs:200`).
- **A tidy acts before its event.** A place that is `Gone` skips the tidy's first `tidy_effect` (`crates/flume-core/src/tidy.rs:188`). So its branch is closed or removed (`tidy.rs:211-227`) and its terminals are tidied (`tidy.rs:247-250`) before `tidy_effect` begins the tidy (`tidy.rs:260`). This breaks "Each side effect begins with an event and commits its outcome".
- **Restart scenarios:** only `start`, `submit` and `launch-fix` have a scenario of a restart while the effect is open. None covers `make`, `ready`, `close`, `hand`, `confirm`, `show`, `open-branch`, `close-branch` or `tidy`.
- **Fix:**
  - Run `show` and `open-branch` again as the table says.
  - Run an open make again, rather than undoing it, and end each effect with its outcome or `EffectFailed`.
  - Make `make_checkouts` take checkouts that stand.
  - Begin the tidy before its first step.
  - Add a scenario of a restart with each kind of effect open.

### A request that no transition takes is not refused, or commits

This breaks the `place-machine` requirement "A request that no transition takes is refused".

- **A drop of a tidied place:**
  - `decide` answers `Taken` for every place that is `Over`, `Gone` or `Tidied` (`crates/flume-core/src/machine/mod.rs:222-237`). `Engine::ask` then answers by `answer_of` and never runs `drop_place` (`machine/mod.rs:378`).
  - So `flume drop` of a tidied place whose end is pending answers `Acted`. The accepted `end-delivery` scenario "Dropped while pending" says it is refused, naming the recipient and `flume confirm`.
  - A tidied place whose ends are all confirmed is never removed by a drop (`crates/flume-core/src/acts.rs:712-746`).
  - The scenario's test calls `drop_place` directly (`crates/flume-conformance/src/engine/end_delivery.rs:877`), so it does not see this.
- **A refused retry:** the retry's guard calls `begun_after`, which can commit a reading (`crates/flume-core/src/deliver.rs:330`). That commit carries the held-back `RetryAsked`, and the guard then refuses with "has begun" (`acts.rs:146-160`).
- **A tidy of a live place:** `decide` has no guard for it. The act answers `not_over` rather than refusing (`crates/flume-core/src/tidy.rs:51`), so `ask` commits `TidyAsked` alone (`machine/mod.rs:398-406`).
- **A drop of a base place** with live places on its branch is tested only through `drop_place` (`base_places.rs:1013`), not through `ask`, and asserts no count of events.
- **Fix:**
  - Guard a drop of a tidied place in `decide` by the act's own refusal, and let `ask` reach the removal.
  - Read no reading inside a guard before the request is taken.
  - Refuse a tidy of a live place in `decide`.
  - Test each refusal through `ask` with the place's events counted.

### Some commits of a place happen outside the place's task

This breaks the proposed `flume-host-decides-each-places-events-in-turn`. The drive store's commit has no compare-and-set (`crates/flume-core/src/held.rs:375-386`), so each of these races the other place's own task.

- **A start's claim.** `settle_place` of any place calls `start_waiting` (`crates/flume-core/src/settle.rs:374`). That calls `claim` for each waiting place, and `claim` commits that place's `RoomRead`, `AgentGone`, `StartRefused` and its start's `EffectBegun` through `act_on` (`crates/flume-core/src/start.rs:650`, from `room.rs:1019`). Only the open after it goes to the waiting place's task (`room.rs:1055-1068`).
- **A session read again.** `session_again` acts on the waiting place (`crates/flume-core/src/live.rs:151`).
- **A fix's end.** A fix's tidy commits `FixEnded` onto its base place from the fix's task (`crates/flume-core/src/fixes.rs:439`, from `tidy.rs:93`).
- **A role's resume.** `resume_by_delivery` resumes a role's run (`crates/flume-core/src/hibernate.rs:332`), reached from `wake.rs:113` and `batch.rs:389` inside another place's settle.
- **Fix:** send each of these to the other place's task, as `open_in` sends a start's open.

### `flume status` still resolves the place in the command's own process

This breaks the proposed `each-command-of-flume-asks-flume-host`, and the task "builds no core of its own".

- **Where:**
  - `run_built` sends `Status` (and `Kinds` and `Store`) to `outcome_of` over `build(profiles::unled())` (`crates/flume/src/commands/mod.rs:657-659`).
  - `act`'s `held` reads that unled core, whose drive store gives no place (`commands/mod.rs:1255`; `crates/flume/src/profiles.rs:105`).
  - So the fallback to a place at `<repository>/places/<name>` (`crates/flume/src/commands/place.rs:88-91`) never applies.
- **Related:** `lane_of` (`commands/mod.rs:866`) and the `settle --on-quiet` path (`commands/mod.rs:746`) pass `&|_| false`. An act on such a place is queued in a task keyed by a location that the reactions do not use (`crates/flume/src/resident.rs:655`), which gives one place two tasks.
- **Fix:** resolve a place's name in flume host, and key the lane by the location that flume host resolves.

### Version 1 and the core still carry a document's old claims

This breaks the brief, "No transition code", and task 10.9.

- **In version 1 and the core:**
  - Version 1's end still admits `noticing` claims (`crates/flume-events/schema/v1/shared.schema.json:1004, 1037, 1079, 1108`).
  - No code writes them: they are built only as `noticing: vec![]` (`crates/flume-core/src/held.rs:809, 924`), and `meaning` never sets them.
  - The core still reads them (`crates/flume-core/src/ends.rs:181-219`, `batch.rs:143-155, 330`, `pending.rs:133`).
  - `batch.rs:22` and `:48-50` say "claims an earlier flume wrote" and "a hand-over the old form recorded".
- **In the tests and specs:**
  - `crates/flume-seams/src/round_trip.rs:5979` (`held_state_written_before_reads_its_old_deliveries`) and the "read from before" tests (`round_trip.rs:1517-2638`) still read `HeldState` as a document of an earlier release.
  - They cite the "State written before" scenarios of `openspec/specs/seam-contracts/spec.md`, which the `seam-contracts` delta does not remove. No document of a place is read any more.
- **Unused definitions:** `shared.schema.json` still gives `cleared` (469), `delivery` (661), `stage_set` (2524, "as the event sets it whole") and `stage_state`, and `generated/v1.rs` gives their types. No event uses them.
- **Fix:**
  - Remove `noticing` from version 1, and the branches and tests that read it.
  - Have the `seam-contracts` delta remove the requirements of a document written before.
  - Remove the unused definitions.

### Five scenarios are not held as written

- **`place-machine`, "A drop repeated"** (`crates/flume-conformance/src/engine/place_machine.rs:443-450`): the test compares only the answers' `act` and `place`, not their `status` and `tidy`.
- **`caller-acts`, "An answer not taken"** (`crates/flume-conformance/src/engine/caller_acts.rs:1131-1146`): "nothing is typed" is checked only by the refusal's words, never by what the terminal received.
- **`held-state`, "A wait opened and ended"** (`crates/flume-conformance/src/engine/held_state.rs:396-420`):
  - The test asserts only the wait's span and `on`. The requirement also names its move, its stage and since when.
  - The end is not shown to be absent before the retry.
- **`seam-contracts`, "The store's operations":** no test. It holds only by the `Store` trait's shape. The fake store keeps a log of its operations (`crates/flume-fakes/src/store.rs`) that a test can read.
- **`place-machine`, "A make that fails":** the scenario says that the place's events "are" the request, the make begun and its failure. The test also expects `PlaceGone` and `TraceEnded` after them. Say in the scenario what the test holds.
- **Fix:** each test asserts every part of its scenario's THEN.

The resident's tests of "A stop and a retry at once" and "Two settles at once" build the core without `.with_tasks()` and `.with_elsewhere()` (`crates/flume/src/resident.rs:969`, `:1026`), unlike flume host's core (`resident.rs:756`). So a fix's launch runs in the base place's task, not in its own task, and no test covers a stop while a retry's readiness runs.

### flume host's shutdown and its tasks

These were read, not run.

- **Shutdown can hang.** An effect's core call is a `spawn_blocking` that nothing tracks (`crates/flume/src/resident.rs:591`). The host drops its runtime with no `shutdown_timeout` (`resident.rs:706-808`), so a stop waits for a running hand, up to its bound of minutes, or for a readiness. `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate` has the tracker hold every task.
- **A possible deadlock.**
  - `InTask::make_place` holds the host's read guard (`resident.rs:550`) and blocks on `recv` (`resident.rs:336`) for an item queued behind earlier items of the new place's task.
  - Each of those items first waits for `host.read()`.
  - A writer queued meanwhile on `on_host` waits on both, and tokio's `RwLock` gives that queued writer priority over new readers.
- **The whole environment.** A hook sends its whole process environment (`crates/flume/src/commands/mod.rs:809`; `crates/flume/src/profiles/agent/claude/hook.rs:152-163`). The design says `env` holds only the variables the command reads.

### The `[host] managed` refusal where flume's state folder is not there

- **The requirement:** the `command-line` delta's "A command refuses where the service manager keeps flume host" says that the refusal names the socket and the service manager.
- **What happens:** where flume's state folder does not exist, the refusal carries `socket_from`'s words, that the state folder is not there (`crates/flume/src/served.rs:168`), and names no socket. No test covers it.
- **Sluice:** design.md says that the start follows sluice's `host_process/client.rs`, "so the two tools start their residents by one design". Sluice starts its host in a new session (`setsid`), not a process group. Its host rotates its own log, and its managed refusal names the log.
- **Fix:** name the socket in every managed refusal. Then either reconcile the start with sluice's, or say in the design where and why the two differ.

### Help, pages and comments still describe what went

- **Pages:**
  - `site/src/content/docs/architecture/overview.md:124`, "It runs nothing between its commands", contradicts the page's own line 39.
  - `site/src/content/docs/guides/new-to-flume.md:91`: "flume runs no process of its own between commands".
  - `site/src/content/docs/reference/state.md:177, 200`: "A held state an earlier release wrote reads with…".
- **Help and doc comments:** the `flume host` help (`crates/flume/src/commands/mod.rs:246`) and `resident.rs:1-2` say only "run by the host's service manager". They leave out the start on a bare install.
- **Comments in `flume-core`:**
  - Comments still call a place's `HeldState` its document (`batch.rs:48, 215`, `ends.rs:267`, `line.rs:89`).
  - `crates/flume-seams/src/fold.rs:291` says "each part the event names set whole".
  - The `stall_facts` doc (`crates/flume-core/src/held.rs:860-864`) describes a reading again that the code no longer does.
- **`tasks.md`:** task 2.5 names `EndDelivered`, `EndNoticed`, `HoldLapsed`, `RoleWoken` and `BaseTakenIn`, which version 1 no longer holds.
- **design.md:**
  - The engine-over-the-drive-store decision lists 15 tables. The profile has `places`, `stages`, `ends`, `effects`, `requests`, `events` and `changes`, with holds, waits, fixes, the submission and the chart as JSON columns of `places`.
  - The flume host decision says that a place's hooks run in the task. The code and the `command-line` delta run them beside it.
  - The same decision says both that an awaited answer is read "outside every task" and that it is read "in the place's task".
- **The deltas:** they name `flume started` and `flume received`. The commands are `flume ack started` and `flume ack received`.
- **Fix:** say what the code does.

### Comments added by this change still cite by number

The person's rule is no numbered references in comments, docs or help. Nine added lines outside `openspec/` cite by number:

| File | Citation |
|---|---|
| `crates/flume-core/src/effects.rs:16` | "(12, 49, 175)" |
| `crates/flume-core/src/effects.rs:28` | "(175, 176)" |
| `crates/flume-core/src/launch.rs:1064` | "(193)" |
| `crates/flume-core/src/wait.rs:70` | "…225; design 9)" |
| `crates/flume-seams/Cargo.toml:14` | "(design 2)" |
| `crates/flume-seams/src/merge_queue.rs:23` | "(112)" |
| `nix/modules/darwin.nix:12` | "(record 0082; core.13)" |
| `nix/modules/nixos.nix:13` | "(record 0082; core.13)" |
| `plugins/herdr/tests/run.sh:384` | "(design 8)", in a case's name |

- **Fix:** name the claim, or drop the reference.

### Smaller points

- **`AgentWatched`.** `watched` and `quiet_since` (`crates/flume-core/src/end.rs:105-158, 391-421`) clone a start, change it, and compare it field by field with the held one. They commit all five of the watch's fields, even those the act did not decide. `each-event-of-a-place-holds-its-own-facts` gives only the facts the act decided.
- **`checkout_held.folder`** (`shared.schema.json:443`) is a free string. The code writes a basename, but the schema admits a path. `a-tools-store-holds-no-repository-content` asks the schema to refuse a path.
- **`client_id`** in `crates/flume/src/profiles/drive/livestore.rs:271-275` writes a `.new` file and renames it by hand, where `tempfile` does it.
- **`Submitted`** is committed with no effect key where no submit is open (`crates/flume-core/src/submit.rs`).
- **`no_tool_is_named_outside_a_profile`** (`crates/flume-conformance/src/no_tool.rs`) has three gaps:
  - it reads only `.rs` files;
  - it splits words on `_`, so `HERDR_PANE_ID` and `CLAUDE_CONFIG_DIR` pass;
  - it does not know `rex`.

## Not archived

The change stays at `openspec/changes/each-place-is-a-state-machine-built-from-its-events/`. Nothing of its specs was written to `openspec/specs/`.
