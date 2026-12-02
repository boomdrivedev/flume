# Verify

This report checks the change at `67f36ac3`, on `change/each-place-is-a-state-machine-built-from-its-events`, cut from `main` at `644664f1`.

**Verdict.** The work falls short, so the change is not archived.

- The whole checks pass.
- OpenSpec reads every task done, and the change is valid under `--strict`.
- One requirement of `place-machine` is not met by the code: a launch asked again under its id is refused, not answered as the first was.
- Two ticked tasks are not done as they say: 10.42 (no added line cites a clause by number) and 10.28 (the comments, the pages and the design say what the code does).
- Some scenarios are not held as written by their tests.

The sections below name each finding. The change goes back to its code stage with them.

## The whole checks

`sluice exec main` ran once on the branch as it stood. It exited 0: "passed: 37 tasks (7 replayed)", and sluice recorded 30 results under their keys for `67f36ac`. sluice ran again, in the same run, the four tasks it replayed with no result it recorded (`conformance:coverage`, `conformance:test`, `plugin-herdr:test`, `site:build`), and each passed.

| Task | Result |
|---|---|
| `events:test` | passed |
| `seams:test` | 139 passed |
| `fakes:test` | 72 passed |
| `core:test` | 89 passed |
| `conformance:test` | every test passed: the engine's 12 modules, `no_tool_is_named_outside_a_profile`, the seams' 16 and the suite's own |
| `conformance:coverage` | every clause cited by the suite's 1226 scenarios |
| `flume:test` | every test target passed |
| `flume:tools` | 152 passed, the walkthroughs among them |
| every crate's format and lint, `nix:format`, `nix:lint`, `nix:typecheck`, `nix:test`, `plugin-claude:validate`, `plugin-claude:test`, `plugin-herdr:lint`, `plugin-herdr:test`, `site:build`, `root:changes`, `root:format`, `root:layers`, `root:targets`, `root:versions` | passed |

`main` stood at `d4a499b` when the checks ran. sluice ran the checks that the branch's own changes affect since `644664f`.

## OpenSpec

- `openspec instructions apply --change each-place-is-a-state-machine-built-from-its-events --json`: `all_done`, 98 of 98 tasks ticked.
- `openspec validate each-place-is-a-state-machine-built-from-its-events --strict`: "Change 'each-place-is-a-state-machine-built-from-its-events' is valid".
- `root:changes` passed, so each spec the change writes is valid under `--strict`.

Ticked tasks do not mean the work is done. Tasks 10.28 and 10.42 are ticked, but the sections below show that each still falls short.

## What holds

This stage and its reviewers read the code against all 16 deltas and the design.

- **What goes is gone.**
  - `Engine::create`, `Engine::update`, `Engine::remove_held`, `Step`, `TRIES`, `stamp`, `refresh_waiting` and `Engine::with_tasks` are gone.
  - The compare step is gone: `keep_drive`, `Kept`, `events_between`, `launch_of`, `takes_back`, `facts_between`, `facts_of_held`, `held_places`, `phase_rank`, `facts_of_status` and `agreeing`. `drive.rs` keeps only `LOCAL_DRIVE`, `STORE`, `drive_of`, `store_id_of` and `store_id`.
  - `Places`, `PlaceFacts`, `NoticeClaim`, `noticing`, the store seam's `read`, `read_every`, `write` and `Versioned` of a place, and the fake store's scripts of a place's document are gone.
  - The tests of the compare step and of a document written before are gone.
- **What the design adds is there.**
  - `machine::Request`, `decide`, `answer`, and `Engine::ask`, `react`, `run_effect`, `conclude` and `awaited` exist.
  - The walkthrough `a_fixs_events_are_in_the_order_flume_made_them` exists (`crates/flume/tests/profiles/tools/walkthroughs.rs:1167`).
- **Each event holds its own facts.** Version 1 is closed, each event requires `place`, `lease` and `at`, and `meaning` gives each event its meaning by its name for the fold and the materializers alike.
- **The last verify's findings.** Tasks 10.21 to 10.42 answer them, and each task's check passes in the whole checks. This stage read these again and found them fixed:
  - every kind of effect run again at a restart, with a scenario for each, and a tidy begun before its first step;
  - a request its guard refuses commits nothing, each refusal asked through `ask`;
  - version 1 and the core hold no notice's claim, and no test reads a document written before;
  - the signals of an act held until its answer (`a_collector_that_never_answers_holds_no_answer` passes);
  - the managed refusal naming the socket and the service manager;
  - the two specs over 500 characters a requirement (`root:changes` passes);
  - the nine lines that cited by number;
  - "A drop repeated", "An answer not taken", "A wait opened and ended" and "The store's operations", each now held as written.
- **The scenarios.** Every scenario of the deltas has a test, and most hold every clause of their THEN. The ones that do not are named below.

## Findings for the code stage

### A launch asked again under its id is refused

This breaks the `place-machine` requirement "Each request carries an id and is committed once". Its text: "A request whose id the place's events already hold SHALL be answered as the first was and SHALL commit nothing."

- **What happens:**
  - `Request::place` gives `None` for a launch and for a `needs` (`crates/flume-core/src/machine/mod.rs:128`).
  - So `Engine::ask` never runs `decide`'s check of the request's id for either (`machine/mod.rs:460`), and goes straight to the act.
  - A launch asked again under the id its `LaunchAsked` holds reaches `ask_launch`, which refuses it with "the place … already stands" (`crates/flume-core/src/held.rs:281-285`, `:303-305`).
- **No test asks a launch twice.** The scenario "One retry asked twice" covers a retry alone.
- **Fix:**
  - Answer a launch, and a `needs`, whose id the place's events hold, as the first was answered, with no event.
  - Test it through `ask`.

### Added lines still cite clauses by number

This is task 10.42: "No line this change adds cites a clause by number, in the code, the plugins' tests and the spec deltas alike; a claim is cited by its name". The nine lines the last verify named are fixed. These comment lines that the branch adds cite by number, and `main` holds no such line:

| File | Citation |
|---|---|
| `crates/flume-core/src/acts.rs:87` | "(31, 35, 51)" |
| `crates/flume-core/src/acts.rs:99` | "(31, 175)" |
| `crates/flume-core/src/chart.rs:113` | "(31, 175)" |
| `crates/flume-core/src/close.rs:154` | "(31, 35, 51)" |
| `crates/flume-core/src/hibernate.rs:495`, `:529` | "(31, 212)" |
| `crates/flume-core/src/machine/mod.rs:737` | "(6, 37, 38, …)" |
| `crates/flume-core/src/start.rs:1041` | "(6, 37, 38, …)" |
| `crates/flume-core/src/start.rs:1058` | "(29, 144, 190, 196)" |
| `crates/flume-core/src/submit.rs:664` | "(131)" |
| `crates/flume-core/src/tidy.rs:386` | "(43, 62)" |
| `crates/flume-core/src/uncarried.rs:138` | "(31, 35, 112, 146, 179)" |

The added lines also carry citations that `main` held on other lines, rewrapped or moved. Examples are `acts.rs:127`, `:344-345`, `close.rs:184`, `end.rs:266`, `:282-283`, `open_sessions.rs:272`, `spent.rs:135-136`, `standing_role.rs:205-206` ("core.5, core.13, core.18"), `start.rs:71`, `:1106`, `:1112-1113`, `unsettled.rs:70`, `:91`, and `crates/flume-seams/src/round_trip.rs:4497`, `:5546`.

- **Fix:** name the claim, or drop the reference, on each line the branch adds. A search of the added lines of `git diff main...HEAD` for a parenthesis of numbers finds them all.

### The comments, a page and the design say what the code no longer does

This is task 10.28: "The help, the pages, the comments and the design say what the code does", and "the state reference keeps no line of a place an earlier release wrote".

- **The wait.**
  - The module doc of `crates/flume-core/src/wait.rs:7-12` says that while no caller keeps watch, a wait "settles the places where something is pending before each reading after its first".
  - The doc of `wait` (`wait.rs:66-69`) says the same.
  - The code settles nothing, and the `end-delivery` and `stream-terminals` deltas say that a wait settles nothing.
- **The token.** `site/src/content/docs/reference/state.md:379` says of `token`: "a record an earlier release wrote is given one by its first settle". The branch removed that code: `with_token` now only reads the place (`crates/flume-core/src/deliveries.rs:326`), and its doc says "no later act gives it one".
- **`ChartSessionsRecorded`.**
  - design.md decision 11, task 2.6 and task 4.11 say a statechart's stage commits `ChartSessionsRecorded`.
  - Version 1 holds no such event, and `crates/flume-events/tests/schema.rs:204` asserts that it does not.
- **The machine's shape.**
  - design.md decision 4 gives `react(state, readings, now) -> Reaction` and `answer(state, request) -> Option<Answer>`.
  - The code has no `Reaction`. `Engine::react` (`machine/mod.rs:615`) runs `settle_place` and gives the effects' keys. `answer` (`machine/mod.rs:829`) takes the engine and calls `Engine::answer_of`.
- **The tables.** design.md decision 9 says that a place's removal deletes its rows from every table but `events`. `v1.PlaceRemoved` leaves its row of `changes` too (`crates/flume/src/profiles/drive/livestore.rs:590`).
- **The place's folder.** The `seam-contracts` delta says the state folder profile removes the place's folder at its tidy. The code removes it at `PlaceRemoved` (`crates/flume-core/src/held.rs:665-688`), so a tidied place with an end pending keeps its folder until the end is delivered, as `made_things.rs:372-383` asserts. Say in the delta what the code does.
- **`FixKind`.** The `seam-contracts` requirement on the forecast and fixes says `FixKind` is "on `PlaceRecord`". It is in `Materials.fixes_as` (`crates/flume-seams/src/material.rs:311`).
- **Fix:** say in each comment, page and in design.md what the code does, or change the code where the delta is right.

### Scenarios not held as written

Each test below exists and passes, but does not assert every clause of its scenario's THEN.

- **`place-machine`, "A retry of a working stage"** (`crates/flume-conformance/src/engine/place_machine.rs:706-718`): asserts only "has begun". The THEN says the refusal names the agent and its stop. The refusal does name them (`crates/flume-core/src/acts.rs:167-170`), but no assertion holds it.
- **`place-machine`, "A stop's close beside the task"** (`place_machine.rs:237-247`): the close's `start` and "the agent is gone" are not asserted.
- **`place-machine`, "A stop and a retry at once"** (`crates/flume/src/resident.rs:1102-1158`):
  - The THEN says the place ends "as one of them alone would leave it".
  - The test builds its set from both acts run one after the other, in each order, never from either act alone. So it accepts a state the scenario rejects.
  - Change the test or the scenario so they say one thing.
- **`place-machine`, "Through a fix's life"** (`crates/flume/tests/profiles/tools/walkthroughs.rs:1189-1245`):
  - The make begun and the place made are not shown to follow the request directly.
  - "The landing last" is held only against the events the scenario names.
- **`place-machine`, "Each kind of side effect open at a restart"** (`place_machine.rs:1131-1384`):
  - The undo's close of a branch restarts the host before the close begins (`place_machine.rs:1343-1346`), not while it is open.
  - The readiness never ran a first time, so "taking what its first run did" is not shown.
  - For a close, a confirm and a branch's open, it is shown only by an outcome that is not `EffectFailed`, with no count of the seam's calls.
- **`place-machine`, "A launch's materials"** (`place_machine.rs:604-610`): only the first stage's prompt is looked for in the events, and only where it has 8 characters or more.
- **`command-line`, "A message while its hooks run"** (`crates/flume/tests/profiles/hooks_claude.rs:541-603`): nothing holds that the message is still unanswered when the `deliver` hook runs, so "answered once the agent took the words" is not held.
- **`drive-stores`, "A refused place first"** (`place_machine.rs:1713-1717`): the store's words are not asserted, and every commit of the place is refused, where the scenario says the next one.
- **`seam-fakes`, "A place set up by its events"** (`place_machine.rs:1767-1774`): the place is not compared with one a launch over the fakes leaves. Only its phase, its open effects and its brief are checked.
- **`seam-contracts`, the fake agent's deliver** (`crates/flume-seams/src/round_trip.rs:2236`): nothing asserts that `deliver` answers offered once the fake is told to offer it.
- **`caller-acts`, "Two answers at once"** (`crates/flume-conformance/src/engine/caller_acts.rs:1064`): the refusal's time of the claim is not asserted.
- **`base-places`:** no test covers "a launch refused because the fix's place now stands SHALL take that place as the fix".
- **`statechart-kinds`:** no test asserts that a tick commits `ChartTicked` and an `EffectBegun` for each effect it planned.
- **Fix:** each test asserts every part of its scenario's THEN, and a test is added for each requirement clause named here that has none.

### Smaller points

- **A commit the leader did not confirm.** `commit` in `crates/flume/src/profiles/drive/livestore.rs:293-317` refuses after the session's store took the events, where the leader does not confirm them within 30 seconds. The act is then refused while its events may stand. This predates the change, but the change now ends an act on a refused commit.
- **Places in order of id.** `crates/flume-conformance/src/seams/drive.rs:326-345` commits the places in the order of their ids, so it does not show that `places()` sorts by id.
- **A refusal on LiveStore.** The scenario "commit refused whole" returns early over the LiveStore profile, which cannot be told to refuse (`crates/flume/tests/profiles/drive_livestore.rs:101`). Only the schema's refusal holds all or none there.

## Not archived

The change stays at `openspec/changes/each-place-is-a-state-machine-built-from-its-events/`. Nothing of its specs was written to `openspec/specs/`.
