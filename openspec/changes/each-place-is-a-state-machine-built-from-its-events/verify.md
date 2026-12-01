# Verify

The change at `7601bab1`, on `change/each-place-is-a-state-machine-built-from-its-events`, cut from `main` at `644664f1`.

Verdict: the work falls short, and the change is not archived. The whole checks fail. The change does not yet do what the person asked: each event still holds the whole state of its place, and ends and waits are still made by comparing two copies of it. The change goes back to its code stage with the findings below.

## The whole checks

`sluice exec main` ran once on the branch as it stood. It failed:

- `conformance:test`, `no_tool_is_named_outside_a_profile`: "a tool is named outside a profile", at `crates/flume/src/commands/mod.rs:803` (`claude`), `crates/flume/src/commands/mod.rs:945` (`claude`) and `crates/flume-seams/src/fold_tests.rs:299` (`herdr`).
- `flume:test`, `a_watch_over_a_scratch_repository` (`crates/flume/tests/commands.rs:824`): "the watch's steps: submit fix/one, step main, step main, step main", 3 where 2 was expected.
- `flume:test`, `a_wait_exits_by_its_outcome` (`crates/flume/tests/commands.rs:1193`): the answer was `{"refused":{"refusal":{"reason":"flume needs runs only in an agent flume started, and FLUME_SECRET is not set"}}}`.
- `flume:tools`, the walkthrough `s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run`: failed.

These passed: `events:test`, `seams:test` (146), `fakes:test` (72), `core:test` (88), `flume:test`'s unit tests (426), and the rest of `conformance:test`. `flume:tools` was still running when this report was written. Its other results are not recorded here.

## OpenSpec

- `openspec instructions apply --change each-place-is-a-state-machine-built-from-its-events --json`: `all_done`, 56 of 56 tasks ticked.
- `openspec validate each-place-is-a-state-machine-built-from-its-events --strict`: valid.
- The versions that design.md lists are all in Boom, proposed and not yet accepted.

The ticked tasks and the strict validation do not make the work hold. The findings below show tasks that are ticked but not done (1.1, 2.2, 4.1, 4.2, 4.14, 7.2, 7.5), and requirements of the deltas that the work does not meet.

## Findings for the code stage

A review read the work against the person's words and the claims (findings 1 to 15). This stage confirmed findings 1, 3 and the part of 5 that `run_effect` shows, by reading the code. The person ruled on finding 10, and the claims carry the ruling.

### 1. Each event holds the whole state of its place

- The person said on 2026-12-01: "why are we comparing things. do you not understand the architecture of cqrs and append only logs and eventing?"
- The proposed `each-place-is-a-state-machine-built-from-its-events` turns down "Each act writes the held state, and keeps beside it the events that its change makes."
- **What the code does:**
  - `Engine::decide` and `decide_as` (`crates/flume-core/src/held.rs:324-370`) clone the place's `HeldState` and let a closure change the clone.
  - `commit_decided` (`held.rs:473-567`) commits the act's event with `Parts::whole(next)`: every stage, the phase, the submission, every end, hold, wait and fix, the trace and the chart.
  - `held.rs:335` and `held.rs:361` compare the clone with the state read (`next == read`).
  - `held.rs:528-556` makes `EndRecorded`, `WaitOpened` and `WaitEnded` by comparing `read` with `next`.
  - `HeldState::apply` (`crates/flume-seams/src/fold.rs`) sets each part from the event, whole, and takes no meaning from the event's name.
  - Forty-one sites commit the catch-all `v1.AgentRead`, which has no field of its own, for acts that are not readings. For example: `acts.rs:327`, `acts.rs:363`, `acts.rs:1085`, `base.rs:125` and `start.rs:1229`.
  - Every event's schema admits every part of the place. `RetryAsked`, `AgentStarted`, `PlaceMade` and `WaitOpened` each list `phase`, `stages`, `submission`, `ends`, `holds`, `waits`, `fixes`, `chart` and the rest.
- **Fix:** each event holds only its own facts. For example: `StopAsked {stage}`, `AgentClosed {effect, stage, start}`, `BranchOpened {effect, revision}`.
  - The fold and the materializers give each event its meaning by its name.
  - `decide` gives a transition's events from the state and the request, and compares no two states.
  - `Parts`, `Parts::whole` and the catch-all `AgentRead` go.
  - Ends and waits are events that an act or a reading commits for what it did, not the difference between two states.

### 2. A hook waits behind its own place's task, which can wait on the hook

- `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up` names as a break "a hook that blocks the agent's turn while flume settles".
- **Where the hook waits:**
  - Each `flume hook` and `flume ack` runs in the task of the place that `FLUME_PLACE` names (`crates/flume/src/commands/mod.rs:894`).
  - The task runs one item at a time (`crates/flume/src/resident.rs:391-399`).
  - The client reads with no bound (`crates/flume/src/served.rs:339`).
- **What the task waits on.** Side effects run inline in the act or the settle, and some of them wait for a hook of the same place:
  - `hand_by_take` waits up to `MESSAGE_BOUND`, 10 minutes, for `flume hook deliver` (`acts.rs:1046-1176`, `batch.rs:679`).
  - `hand` waits twice 60 seconds for the receipt that `flume ack received` writes (`acts.rs:953-998`).
  - The prompt's delivery waits up to 60 seconds (`deliver.rs:192-196`, from `settle.rs:404`).
  - `once_answered` waits too (`agent_acts.rs:191`).
- **Host-wide:** the watch's settle runs on the host lane (`Lanes::on_host`), so every hook on the host waits behind it.
- **The plugin's timeout:** `plugins/claude/hooks/hooks.json` gives each hook 20 seconds.
- **Fix:**
  - The place's task commits `EffectBegun` and returns. The effect runs as a child task and sends its outcome to the inbox.
  - No act or settle polls inside the task for a hook.
  - An agent's ack reaches the task as a reading that does not wait behind an effect.
  - The client's wait is shorter than the plugin's timeout.
  - Add a test that sends `flume message` to an agent of the Claude profile through flume host while its hooks go over the socket.

### 3. Ten side effects begin with no event and end with no outcome

This breaks the `place-machine` requirements "Each side effect begins with an event and commits its outcome" and "Each side effect runs once across restarts", and the proposed `an-act-is-done-only-after-its-event-is-committed`.

- **Which effects begin with an event:** only make, a launch's ready, start, submit, launch-fix and tidy commit `EffectBegun` (`launch.rs:968,973`, `start.rs:1334`, `submit.rs:334`, `fixes.rs:462`, `tidy.rs:341`).
- **Outcomes no code commits:** `AgentClosed`, `WordsHanded`, `OutcomeConfirmed`, `EndDelivered`, `EndNoticed`, `RoleWoken`, `CluesShown`, `BranchOpened`, `BranchClosed` and `BaseTakenIn`.
- **Side effects that run with no beginning event:**
  - A close of an agent, at 12 sites (for example `acts.rs:113`, `end.rs:99`, `tidy.rs:123`). A failed close is pushed onto `failures` in an `AgentRead` (`end.rs:329-337`).
  - A handover of words (`acts.rs:915`, `open_sessions.rs:101`).
  - The confirm (`submit.rs:208`, `submit.rs:392`).
  - A retry's readiness (`acts.rs:358-369`).
  - A base place's open branch (`base.rs:115-129`). Its refusal commits `PlaceRemoved`, not `EffectFailed`.
  - A standing role's checkouts (`standing_role.rs:162-175`).
  - Clues shown (`settle.rs:356`), deliveries, notices and wakes.
- **After a restart:** `Engine::run_effect` (`crates/flume-core/src/machine/mod.rs:451-505`) runs only make, start, launch-fix and tidy again. For every other open effect it fails with "flume stopped before its … ended, and runs it again at no restart". An open submit then leaves `submission.submitting` set, and nothing submits again. Design 5's table says each effect runs again, a submit "by name".
- **Fix:**
  - Each side effect is an `EffectAct` that begins with `EffectBegun` and ends with its own outcome event, or with `EffectFailed` and its words.
  - `run_effect` runs each effect again as design 5's table says, the safe repeat first.
  - Add a scenario of a restart while each kind of effect is open.

### 4. A request that the act then refuses is already committed

This breaks the `place-machine` requirement "A request that no transition takes is refused": it "SHALL commit nothing".

- **What `decide` guards** (`machine/mod.rs:229-275`):
  - a done of a kind that lands;
  - a drop or a done of work that is over;
  - a retry, hold, answer or hibernate of a place that is not live;
  - a stop with no live agent.
- **What happens otherwise:** `Engine::ask` (`machine/mod.rs:321-345`) commits the request, then runs the act from before this change, which refuses only after the commit. For example:
  - A retry naming a stage the place lacks commits `RetryAsked {stage: null}` and is then refused (`acts.rs:228-235`).
  - A drop of a base place with live places on its branch commits `DropAsked` and is then refused (`acts.rs:618-632`).
  - A message, a priority, a finish and a resume have no guard at all.
- **Fix:** every refusal of an act becomes a guard in `decide`, before the commit. Add a scenario for each kind of request that a guard refuses.

### 5. Some commits of a place happen outside the place's task

This breaks the proposed `flume-host-decides-each-places-events-in-turn`, which names as a break "an event decided on a state that misses an event of the place committed before it".

- **`run_effect` commits outside the task:**
  - It runs in a child task beside the place's task (`resident.rs:416-421`).
  - For make, launch-fix and tidy it commits by itself (`machine/mod.rs:455-497`, through `make_effect`, `launch_fix` and `tidy_place`). Design 4 says it "commits nothing".
  - Because of finding 1, such a commit from a stale read puts back each part that another commit changed.
- **Another place's launch:** `launch_fix` and a role's wake commit the other place's `LaunchAsked` from the base place's task.
- **`flume wait`:** it runs beside every task (`commands/mod.rs:903`, `reads_alone`), and can commit an `AgentRead` through `record_deliveries` (`deliveries.rs:481`).
- **Fix:**
  - `run_effect` gives an `Outcome` and commits nothing.
  - `conclude` runs in the place's task.
  - A fix's launch or a role's wake is a request to the new place's task.
  - A wait commits nothing, or asks the place's task.

### 6. Version 1 is not closed, and the fold does not read the generated types

This breaks `each-stores-schema-is-closed-json-schema-one-folder-per-version` and `each-stores-events-have-one-schema-and-one-generator`.

- **Open properties:** 59 properties have no type and no constraint:
  - `phase` in 50 event files, for example `StopAsked.schema.json:33`;
  - in `shared.schema.json`: `forecast_held.forecast`, `submission_held.verdict` (`:1091`), `end_held`'s `verdict` and `over`, and each `cause`.
- **Why they are open:** their descriptions say "as flume's Phase writes it" and "as flume's Verdict writes it". The generated Rust gives `serde_json::Value` for each.
- **The fold's types:** `fold.rs` and the materializers read events through flume-seams' `Parts`, `Phase` and `EndHeld`, not the generated types.
- **A path in the events:** the open `forecast` carries a conflict's file paths into the events.
- **Fix:**
  - Give each field a closed schema.
  - Read events through the types weir writes.
  - Keep file paths out of every event.

### 7. A change to the place's record is lost

- `base.rs:126` sets `held.place.base_revision` in an `AgentRead`.
- `Parts` (`fold.rs:63-111`) holds no part of the record, so the fold never sets it.
- The base place keeps the revision its launch read.
- **Fix:** an outcome event holds the revision, such as `BranchOpened {revision}`, with its fold case. Finding 1's fix covers this.

### 8. Code outside a profile names a tool

This breaks `code-outside-a-profile-names-no-tool`, and is the failing `no_tool_is_named_outside_a_profile` above.

- **Where:**
  - `crates/flume/src/host/mod.rs:196-199`: `HERDR_PANE_ID`, `HERDR_SOCKET_PATH`, `REX_BLOCK`, `REX_SERVER`;
  - `crates/flume/src/commands/mod.rs:803` and `:945`: `crate::profiles::agent::claude::hook::Start`;
  - `crates/flume-seams/src/fold_tests.rs:299`: `profile: "herdr"`.
- **Fix:**
  - Each terminal and agent profile names the caller's variables it reads, and the commands get them through `profiles.rs`.
  - The fold test uses a name that is no profile's.

### 9. Version 1 and the core carry the old forms of documents written before this change

The brief says: "No transition code. An agent moves the state of each live place on this host into events once, by a command that is not committed." Design.md says: "No code moves a host's documents."

- **In version 1:** `end_held` keeps "its deliveries of the old form" (`shared.schema.json:1023`), and `answerer_read` keeps a stall "an earlier flume recorded".
- **In the core:** `held.rs:926` (`read_earlier_stall`), `deliveries.rs:331-345`, `reading.rs:170` and `batch.rs:22,49`.
- **In the tests:**
  - `crates/flume/tests/profiles/store_state_dir.rs:140` (`a_document_from_before_reads_as_no_place`);
  - `crates/flume-conformance/src/engine/held_state.rs:56`;
  - the "written before" and "earlier flume" scenarios in `end_delivery.rs`, `caller_waits.rs`, `role_waking.rs` and `stage_runs.rs`.
- **Fix:** the uncommitted move program writes the current forms. The old-form fields go from version 1, with the branches and tests that read them.

### 10. On a bare install, a command starts flume host

The person ruled on 2026-12-01: "follow the accepted the-service-manager-starts-each-resident@d0e66e466414. On a bare install, a command that finds no flume host starts it, then asks it. Where the service manager keeps flume host, a command that finds none refuses and names the service manager."

**The claims that carry the ruling.** Each is proposed under the cause `each-place-is-a-state-machine-built-from-its-events`:

- `each-command-of-flume-asks-flume-host@581e577415d8`;
- `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue@7f4f719b3eaf`;
- `flume-host-serves-status-and-its-subscription-on-its-socket@38e4a20dcec5`.

**What the code does.** Every command that finds no flume host refuses on every host (`asking` in `crates/flume/src/commands/mod.rs`, and the words at `crates/flume/src/served.rs:167-215`).

**Fix:**

- **Where no flume host answers,** a command reads the host's settings, as sluice's client reads `[daemon] managed` (`crates/sluice/src/host_process/client.rs` on sluice's main).
  - Where the settings say the service manager keeps flume host, the command refuses, naming the socket and the service manager, and starts nothing.
  - On a bare install, the command starts flume host as sluice's client starts its host process, then asks it. Two commands at once start one flume host. The command waits a bounded time and otherwise refuses, naming flume host's log.
- **A hook** starts nothing, and exits 0 as it does now.
- **Within the change,** these follow the ruling:
  - the `command-line` delta's requirement "A command refuses where no flume host answers" and its scenario;
  - "No flume host" of `drive-stores` and of `command-line`;
  - task 7.6;
  - design.md's table of versions, its decision 8 and its risk line on a host whose service manager runs no flume host;
  - `site/src/content/docs/reference/commands.md`.
- **Tests:** add a scenario of a bare install whose first command starts flume host, and one of a host whose settings say the service manager keeps it.

### 11. Commands still run in their own process, but only in tests

This breaks `a-tool-has-no-mode-that-only-its-tests-use`, and the proposed `each-command-of-flume-asks-flume-host`, which names as a break "a command that builds the core and acts on a place in its own process".

- **`run`:** `commands::run` (`crates/flume/src/commands/mod.rs`) runs any command's act in the calling process over the core it is given.
  - The binary never calls it; `main.rs` calls `run_built`.
  - The 20 tests of `crates/flume/tests/command_line.rs` call it (`:30`, `:848`). That is how "A refusal" of `command-line` is tested, with no flume host.
- **`flume status <kind>--<name>`:** it builds a core in the command's own process.
  - `run_built` sends `Command::Status` to `outcome_of` over `build(profiles::unled())` (`commands/mod.rs:658-660`).
  - `act` resolves the place through `held = |place| build()…core.held(place)` (`commands/mod.rs:1221-1222`), which `place::place` calls twice (`crates/flume/src/commands/place.rs:84`).
  - Over `Unled`, `held` is always false, so the fallback to a place at `<repository>/places/<name>` never works.
  - Task 7.5 says each such command "builds no core of its own, `flume kinds lock` and `flume host` apart".
- **Fix:**
  - The tests go through the socket, or through the act that flume host runs, and `run` goes.
  - `flume status` resolves the place in flume host, as every other command does.

### 12. Two new tests do not run on a paused current-thread runtime

This breaks `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`.

- **Where:**
  - `crates/flume/src/served.rs:1114` (`an_act_is_answered_once_its_answer_stands`) uses `#[tokio::test]` with no paused clock;
  - `with_core` (`crates/flume/tests/commands.rs:627`) builds `new_multi_thread()`.
- **Fix:** `#[tokio::test(start_paused = true)]` and a current-thread runtime.

### 13. Help and pages still describe the compare step and the documents

- **The compare step:**
  - `crates/flume/src/commands/mod.rs:413`, the help of `flume store`: "flume host brings the store into line before it answers";
  - the comment at `crates/flume/src/served.rs:857` says the same.
- **`site/src/content/docs/architecture/overview.md`:**
  - `:32-36`: "Every act reads a place's held state with its version, decides, and writes it back at that version", and "flume runs no process of its own between commands";
  - `:54`: the store seam as "a place's held state with its version".
- **`site/src/content/docs/reference/state.md:277`:** "A place's held state keeps the whole kind its launch read". The kind is now a material.
- **Fix:** say what the store and the place's task do now.

### 14. New comments cite by number

The person's rule is: no numbered references in comments, docs or help.

- **How many:** 240 added comment lines cite numbers. Most are in `crates/flume-seams/src/held.rs` (39) and `crates/flume-core/src/held.rs` (33).
- **Examples:**
  - "(60, 61; design 8)" and "(core.14)" in `crates/flume/src/commands/mod.rs:1-8`;
  - "(43, 62; weir I9)" in `tidy.rs`;
  - "record 0082" in `crates/flume/src/resident.rs:1`;
  - "(design 8)" in `plugins/herdr/tests/fake/flume` and `plugins/herdr/tests/run.sh`.
- **Fix:** name the claim, or drop the reference.

### 15. A library before hand-written code, and a token for each effect

- **The hand-written temporary file:** `written_whole` (`crates/flume/src/profiles/store/state_dir/mod.rs:140`) writes a temporary file, syncs it and renames it by hand. `temporary_at` (`:205`) repeats the same steps. `tempfile`'s `NamedTempFile::persist` does this.
- **The effect's token:** each effect's child task is on the tracker (`resident.rs:416`) but gets no child token. `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate` says "each request or worker gets a child of that token".

### 16. Scenarios whose tests do not hold them as written

This stage read each scenario of the deltas against its test. These tests set the scenario up but do not assert what it says.

**`place-machine`:**

- "A change from elsewhere" (`a_change_from_elsewhere_wakes_its_place_once`, `resident.rs:836`):
  - No event is committed to a running flume host's store. The test sends an id into `follow`'s channel, over a fake machine that knows one place.
  - So "and to no other" cannot fail. Task 7.3 says the test "commits an event of a place from outside flume host's acts".
- "A stop and a retry at once" (`resident.rs:796`): it runs over a stand-in `Place`. It accepts "not stopped, no agent", which neither act alone leaves.
- "A restart while an agent starts" (`place_machine.rs:401`): it never checks that the `AgentStarted` committed is under the start's identity.
- "A drop repeated" (`place_machine.rs:309`): it compares only whether both answers are refusals, not that the second answers as the first.
- "Through a fix's life" (`walkthroughs.rs:1164`):
  - "the landing last" is not asserted, only that the submission comes before the landing;
  - it finds the landing by searching an event's JSON for "landed".

**`drive-stores`:**

- "A delivered stage and a landing" (`place_machine.rs:628`): the keys are written into the test, not read from status.

**`drive-store-profile`:**

- "A commit wakes its place" (`a_commit_tells_of_its_place`, `crates/flume/tests/profiles/drive_livestore.rs:469`): no commit holds events of two places, so "each place's id for the first commit" is never checked.

**`command-line`:**

- "A retry through the socket" (`commands.rs:1966`):
  - it never checks that the stage was lost, nor compares flume host's answer with the core's;
  - the check that `StopAsked` comes before `RetryAsked` cannot fail, since no stop is asked.

**`held-state`:**

- "A start's span before its command" (`held_state.rs:185`): it never orders the beginning event against the agent seam's `command`.
- "A wait opened and ended" (`held_state.rs:276`): `WaitOpened` carries the span alone (`held.rs:541-545`). The requirement says the event that opens a wait names its span, whom it waits on, its move, its stage and since when.
- "The trace round trips" (`held_state.rs:219`): the place "whose events name none of them" is checked only for its waits.
- "A document written before" (`store_state_dir.rs:140`): no place is in flume's store beside the document, so "gives only the places of flume's store" is shown only as an empty list.

**`base-places`:**

- "Two settles at once" (`base_places.rs:1848`): the two settles run one after the other, so neither reads the same forecast conflict as the other.
- "A launch that died between its writing and its making" (`base_places.rs:1875`): the fix is set up with no `EffectBegun` of `launch-fix`, so a reaction finding "a fix begun with no outcome" is never tested.

**`statechart-kinds`:**

- "One tick over one head" (`statecharts.rs:274`): "commits no event" is not asserted.

**`seam-contracts`:**

- "The store's operations": no test. It holds only by the `Store` trait's shape.

**`store-profile`:**

- "A material written and read" (`store_state_dir.rs:95`): "`places/` holds no `.json` document" is not asserted.

## Not archived

The change stays at `openspec/changes/each-place-is-a-state-machine-built-from-its-events/`. Nothing of its specs was written to `openspec/specs/`.
