# Verify

This report checks the change at `b7a051e8`, on `change/each-place-is-a-state-machine-built-from-its-events`, cut from `main` at `644664f1`.

**Verdict.** The work falls short, so the change is not archived.

- **The whole checks fail.** `root:changes` fails: the `deliveries` spec that the change writes fails `openspec validate --strict`.
- **OpenSpec.** It reads all 113 tasks done, and the change is valid under `--strict`. But three ticked tasks are not done as they say:
  - 10.44: its own check prints 22 lines.
  - 10.42: the `deliveries` delta cites clauses by number.
  - 10.45 and 10.28: two pages still say that a wait settles.
- **Requirements.** The code does not meet some requirements of `caller-acts`, `stream-terminals`, `place-machine`, `store-profile`, `drive-store-schema` and `drive-stores`.
- **Scenarios.** Some scenarios are not held as written by their tests.

The sections below name each finding. The change goes back to its code stage with them.

## The whole checks

`sluice exec main` ran once on the branch as it stood. It exited 1:

- "Tasks: 37 completed (15 cached), 1 failed"
- "failed: root:changes"

sluice recorded 26 results under their keys for `b7a051e`. `main` stood at `d4a499b`, and sluice ran the checks that the branch's own changes affect since `644664f`.

sluice found four replayed tasks with no result it had recorded: `core:test`, `events:test`, `seams:test` and `site:build`. It ran each again, and each passed.

sluice also printed: "sluice's sandbox refused the run network-outbound /private/var/run/mDNSResponder (a name lookup, by curl), network-outbound /private/var/run/mDNSResponder (a name lookup, by ssh), file-write-data /Users/chuck/.zsh_history (by zsh) and 8 more". No task failed for it.

| Task | Result |
|---|---|
| `root:changes` | **failed**: "changes: each-place-is-a-state-machine-built-from-its-events would not archive cleanly: the spec deliveries it writes fails openspec validate --strict: Specification 'deliveries' has issues ⚠ [WARNING] requirements[9]: Requirement text is very long (>500 characters)." |
| `events:test` | passed |
| `seams:test` | 140 passed |
| `fakes:test` | 73 passed |
| `core:test` | 89 passed |
| `conformance:test` | every test target passed: the engine's 12 modules, the seams' 16 and the suite's own |
| `conformance:coverage` | passed: "every clause of Parts A and B, I1 to I8 and S1 to S131 at 3a3b287 is cited by the suite's 1238 scenarios" |
| `flume:test` | every test target passed |
| `flume:tools` | 152 passed, the walkthroughs among them |
| `nix:test` | "every case holds" |
| the format, lint and typecheck tasks of every project; `plugin-claude:test`, `plugin-claude:validate`, `plugin-herdr:lint`, `plugin-herdr:manifest`, `plugin-herdr:test`, `site:build`, `root:format`, `root:layers`, `root:targets` and `root:versions` | passed |

## OpenSpec

- `openspec instructions apply --change each-place-is-a-state-machine-built-from-its-events --json`: `all_done`, 113 of 113 tasks ticked.
- `openspec validate each-place-is-a-state-machine-built-from-its-events --strict`: "Change 'each-place-is-a-state-machine-built-from-its-events' is valid".
- `root:changes` fails, so the change would not archive cleanly.

## Findings for the code stage

### The deliveries spec the change writes fails strict validation

The requirement "An engine reads the host's deliveries once for each version" (`specs/deliveries/spec.md:3-12`) is 550 characters.

- Commit `05395a8b` added its last sentence: "The engines flume host builds for its calls SHALL share one reading".
- `openspec validate --strict` refuses a requirement over 500 characters, so `root:changes` fails.
- **Fix:** give the shared reading a requirement of its own, with its scenario.

### Ticked tasks not done

- **10.44.** Its check is `git diff $(git merge-base main HEAD) -U0 -- crates plugins openspec/changes | grep -E '^\+[[:space:]]*(//|#).*\((core\.)?[0-9]+(, *(core\.)?[0-9]+)*[,;)]'`. It prints 22 lines. Commits made after 10.44 was ticked added each of them:

  | Line | Citation | Commit |
  |---|---|---|
  | `crates/flume-core/src/acts.rs:1169` | "(30, 49," | `a47d19af` |
  | `crates/flume-core/src/batch.rs:461`, `:531` | "(43, 75, 214)" | `7881ff41` |
  | `crates/flume-core/src/batch.rs:487` | "(75)" | `7881ff41` |
  | `crates/flume-core/src/deliver.rs:104`, `:282` | "(34, 35)" | `2c7d7823` |
  | `crates/flume-core/src/deliver.rs:262` | "(34," | `2c7d7823` |
  | `crates/flume-core/src/deliveries.rs:625` | "(62; weir 107)" | `a7bb5eb3` |
  | `crates/flume-core/src/fixes.rs:299` | "(3, 203)" | `a7bb5eb3` |
  | `crates/flume-core/src/held.rs:722` | "(2, 76, 193, 206)" | `0851db60` |
  | `crates/flume-core/src/held.rs:773` | "(43, 62; weir 107)" | `0851db60` |
  | `crates/flume-core/src/lib.rs:353` | "(43, 75, 225)" | `05395a8b` |
  | `crates/flume-core/src/line.rs:33` | "(43, 58, 62)" | `a7bb5eb3` |
  | `crates/flume-core/src/start.rs:547` | "(146, 179)" | `365729f8` |
  | `crates/flume-core/src/start.rs:1172` | "(27, 32)" | `365729f8` |
  | `crates/flume-core/src/status.rs:72` | "(43, 62)" | `a7bb5eb3` |
  | `crates/flume-core/src/wait.rs:176` | "(43, 62, 119, 130, 193, 208;" | `a7bb5eb3` |
  | `crates/flume-fakes/src/terminal.rs:365` | "(34, 35)" | `2c7d7823` |
  | `crates/flume-seams/src/held.rs:2277` | "(34," | `2c7d7823` |
  | `crates/flume-seams/src/terminal.rs:577` | "(34, 35)" | `2c7d7823` |
  | `crates/flume/src/profiles/terminal/herdr/mod.rs:2264` | "(34; record 0018)" | `2c7d7823` |
  | `crates/flume/src/profiles/terminal/rex/mod.rs:2076` | "(34)" | `2c7d7823` |

- **10.42.** The `deliveries` delta cites by number. Line 12 has "(43, 75, 225, C.7; core.15, core.17)", and the scenario's THEN at line 17 has "(43, 75, 225)". The check of 10.44 reads only comment lines, so it does not find these.
- **10.45 and 10.28.** "A wait settles nothing" is true in `wait.rs`, but two pages still say that a wait settles:
  - `site/src/content/docs/guides/callers-and-holds.md:178-181`: "while none does, it settles the places where something is pending before each reading after its first".
  - `site/src/content/docs/reference/commands.md:90-93` names `wait` among the commands that settle "first".
  - Both disagree with the `end-delivery` and `stream-terminals` deltas.
- **10.56.** This task deleted `a_document_from_before_reads_as_no_place` (`a7bb5eb3`). The `held-state` delta still holds its scenario "A document written before" (`specs/held-state/spec.md:49-52`), and no test now holds it. The module doc of `crates/flume/tests/profiles/store_state_dir.rs:1-5` still names the deleted test.
  - **Fix:** restore a test, or drop the scenario from the delta.

### Requirements the code does not meet

#### `caller-acts`, "An answer is claimed before it is typed"

A fresh agent's claim is let go before its answer is recorded.

- **The claim.** In `retry_answering`, the claim `_claimed` is taken at `crates/flume-core/src/acts.rs:310-316`.
- **The close.** Where the stage's agent is live, `end_agent_at` begins a close, and the act returns `Awaiting` at `acts.rs:329` without `stand()` on the claim.
- **The release.** The claim's `Drop` (`acts.rs:1053-1077`) then commits `AnswerClaimLet`.
- **The answer.** It is recorded only later, at the close's conclusion (`close.rs:212`, then `retried`, then `AnswerTaken` at `acts.rs:404-414`).

So, while the close runs beside the task, the end holds neither a claim nor an answer. A second answer naming the key passes the claim check (`acts.rs:1103-1124`). The release is also committed for an answer that does get recorded, against "SHALL commit the claim's release where its answer is not recorded".

On `main` the close ran inline, so the answer was recorded before the drop. Only the hand's path is tested for its claim (`crates/flume-conformance/src/engine/caller_acts.rs:1135`, `:1173`).

#### `stream-terminals`, "No terminal decides whether flume runs attended", and its scenario "Two terminals and no watch"

The places are not settled first.

- The delta says that every command that acts on places "SHALL have the places where something is pending settled first, each in its own task".
- **The code.** `settle_pending` (`crates/flume-core/src/settle.rs:309-334`) sends each place's settle to its task through `in_its_task`, which returns at once (`run_in`, `crates/flume/src/resident.rs:613-617`). Then:
  - The act goes on.
  - The acted place's own settle waits in its task behind the act.
  - The `Tidied` that `settle_pending` gives is taken before any settle it sent has run, so it is always empty. Its callers are `tidy.rs:44-45` and `acts.rs:684-685`.
- **The test** (`crates/flume-conformance/src/engine/stream_terminals.rs:502-551`):
  - It asserts only that `trial`'s place reads lost once the drop returns, so it cannot see the order.
  - It asserts nothing of a place under `fake`, where the THEN says "under either terminal".
- `site/src/content/docs/reference/state.md:430` and `reference/commands.md:90-96` also say "first".
- **Fix:** have the act wait for those settles, or have the delta and the pages say that the settles are sent before the act and run beside it.

#### `place-machine`, "Each request carries an id and is committed once"

A request asked again is not answered as the first was in every case.

- **A drop, a done or a tidy.** `ask` finds their place by `held(place)` or `tidied_of` only (`crates/flume-core/src/machine/mod.rs:458-470`).
  - **The place is tidied with an end pending.** `answer_again` calls `answer_of` (`machine/mod.rs:592`). `answer_of` reads `self.held(place)`, which gives none for the location of a tidied place, so it answers `Acted` with no status and no tidy (`:624`). The first drop was answered with its `TidyEnded` report (`hand.rs:551-556`).
  - **A tidy.** It answers as an `Acted` drop (`Request::act`, `:138`), where its first answer was `Tidied`.
  - **The place is removed.** `ask` finds no state, so the act runs again. A drop or a done gives an empty report (`acts.rs:686-692`), and a tidy is refused, naming no place (`tidy.rs:44-46`).
- **A launch.** Once its place is removed, a launch asked again under its id launches anew, since `holding` searches `places()` alone (`crates/flume-core/src/held.rs:176-186`).
- **A stop-short.** Asked again, it is answered with the place's status as it stands now (`machine/mod.rs:592`, `acts.rs:935-942`), not as the first was answered.
- **Tests.** None asks a drop, a done or a tidy twice under one id: "A drop repeated" uses two ids (`crates/flume-conformance/src/engine/place_machine.rs:883-906`).

#### `place-machine`, "Every side effect runs beside its place's task"

An act is answered before the effects that its conclusions began have ended.

- `awaited_in` waits on the awaited effect and on an open make, branch open, readiness, start, close or tidy (`chained`, `crates/flume-core/src/hand.rs:665-675`, used at `:513-521`).
- **A launch or a retry.** A start's conclusion begins the prompt's send (`machine/mod.rs:798-802`, `:866-868`; `deliver.rs:209-221`), so the act is answered while that send is open.
- **A drop.** It is answered while the removal that its tidy's conclusion began is running (`machine/mod.rs:880-882`).
- **Spec and design disagree.** The delta says "each one its conclusions began", and `design.md:131` says a retry is answered "once its agent started".
- **Fix:** narrow the delta, or wait on these effects too.

#### `place-machine`, "Each side effect runs once across restarts", and `store-profile`, "Each place's own folder by its id in the store"

The folder goes before the place leaves the tables, and an interrupted removal is never found again.

- **The order.** `run_remove` deletes the place's own folder, its materials among it, in the removal's run (`crates/flume-core/src/held.rs:762-767`). `PlaceRemoved` is committed only afterwards, in `conclude_removal` (`held.rs:797-806`).
- **Against `store-profile`.** The delta says "SHALL remove the folder once the place is removed from flume's tables".
- **The restart.** flume host finds a place with an open effect through `opened()`, and maps a store change to a place through `place_of()` (`crates/flume/src/resident.rs:458-474`). Both name the place by the location that its materials hold (`held.rs:163-171`, `:201-205`).
  - Once the folder is gone, a restart cannot name the place, so the removal stays open.
  - The same holds where the commit of `PlaceRemoved` is refused.
- **The test.** `a_restart_while_a_launch_is_undone` reacts to the place by a location it already knows (`place_machine.rs:1348-1350`, `:1538-1561`), which does not use flume host's lookup.

#### `place-machine`, "A place's materials stay on its host by their digest", and `drive-store-schema`, "No event carries a path or a repository's content"

`EffectFailed` carries host paths in its words.

- **Examples:**
  - `"something already stands at {location}"` (`crates/flume-core/src/launch.rs:1154`)
  - `"the worktree of {place}, whose launch died, …"` (`held.rs:751`)
  - `"the stage … of {place} holds no start"` and `"{place} binds no merge queue"` (`machine/mod.rs:701`, `:715`, `:739`)
- **The read back.** A make's refusal is read back from those words (`hand.rs:700-718`, `effects.rs:155-171`).
- **A test.** `a_make_that_fails` asserts that the refusal names the location (`place_machine.rs:600-604`).

#### `drive-stores`, "One refused place holds back no other"

The refused act's answer names its place only where the fake store wrote it.

- **The core.** It passes the store's words through unchanged (`crates/flume-core/src/held.rs:630-633`, `acts.rs:291-292`), and nothing in it adds the place.
- **The LiveStore profile.** Its refusals name no place: `crates/flume/src/profiles/drive/livestore.rs:139-145`, `:297-298` and `:327-332`.
- **The test.** `place_machine.rs:2118-2154` passes because the fake writes the place into its own words: `format!("{words}: a commit of the place {place}")` (`crates/flume-fakes/src/drive.rs:335-341`). No drive store contract asks a store to name the place.
- **Fix:** have the core name the place in a refused commit's answer, or have the drive store contract require it of every profile.

#### `place-machine`, "A close names the request it serves"

The delta says a retry's close "SHALL name the retry's own facts" (`specs/place-machine/spec.md:135`). The code does not:

- `CloseFor::Retry` has no fields (`crates/flume-seams/src/held.rs:236-261`), as task 10.55 made it.
- `design.md:177` says a retry's `for` "names none of the retry's words".

**Fix:** say in the delta what the design and the code do.

### Scenarios not held as written

Each test below exists and passes, but does not hold every clause of its scenario.

- **`place-machine`, "One stop-short asked twice"** (`place_machine.rs:1028-1039`): the THEN says "the two answers are equal", and the test compares only their act and place.
- **`place-machine`, "Each kind of side effect open at a restart"** (`place_machine.rs:1372-1401`, `:1785-1799`): the make and the tidy are shown to run again only by their outcome and the end state, with no count of the seam's calls, which task 10.46 names.
- **`place-machine`, "A make that fails"** (`place_machine.rs:606-616`): only the first five events are compared against the list that the scenario gives.
- **`seam-contracts`, "The types of a forecast and a base place's fixes", "Round trips"**:
  - A material is written and compared by its digest alone (`crates/flume-seams/src/material.rs:144-148`), and is read back unfilled (`:241-251`).
  - `a_base_place_with_its_fix_kind_forecast_and_fixes` round-trips only the held state (`round_trip.rs:5351-5358`), so no test reads a `FixKind` back.
- **`seam-contracts`, "A held state with own settings"**: a start's `from` and `own` are materials now (`crates/flume-seams/src/held.rs:2228`, `:2306`). The test only serializes them (`round_trip.rs:1876-1886`), so nothing reads back `env` "by name alone".
- **`drive-store-profile`, "Each event of a place"** (`crates/flume/tests/profiles/drive_livestore.rs:357-359`, `:482`):
  - The WHEN says the events are committed "in an order the machine makes them". The test commits the examples of `TrustAnswered` and `BatchHanded` with no effect of theirs open, and `PlaceRemoved` with no removal begun.
  - The fold and the tables each skip an outcome whose effect is not open (`crates/flume-seams/src/fold.rs:362-365`, `livestore.rs:547-550`), so their meanings are never compared.
  - `BatchHanded` is reached by no scenario mirrored through the profile (`drive_livestore.rs:637-643`).
- **`base-places`, "A fix's launch run again"** (`crates/flume-conformance/src/engine/base_places.rs:2099-2101`): the launch refused because `mend--spring-1` stands is not asserted. Only one make and one `FixLaunched` are.
- **`end-delivery`, "Attended under any terminal"** (`end_delivery.rs:1296-1328`): the scenario runs under the fake terminal alone.

### Smaller points

- **Earlier points still open.** Two smaller points from the last verify still stand:
  - `commit` in `livestore.rs:287-334` refuses an act after the session's store took its events, where the leader does not confirm them within 30 seconds.
  - "A commit refused whole" returns early over the LiveStore profile (`drive_livestore.rs:99-103`, `crates/flume-conformance/src/seams/drive.rs:195-199`).
- **Comments that describe the old code:**
  - `livestore.rs:333-334`: a removal deletes rows "from every table but `events`".
  - `chart.rs:1-11`, `:125-133`: a tick written "by compare-and-set".
  - `fixes.rs:1-23`.
  - `acts.rs:801`, `:1033`.
  - `submit.rs:235`.
  - `crates/flume-seams/src/held.rs:95-108`: a fix's end "written by the fix's own settle", and the trace "at the first write of a document written before".
  - `crates/flume-conformance/src/engine/end_delivery.rs:675-681`: the third settle "reads them whole once", where the test asserts none.
- **The design's event table.** In `design.md` decision 3, the table does not name `TrustAnswered` or `BatchHanded`, and it names `PromptSent` a reading. Decision 7 and `is_outcome` (`fold.rs:104-110`) take all three as outcomes.
- **A refusal with no flume host.** Every such refusal says "the host's service manager runs flume host" (`crates/flume/src/served.rs:184`, `:247-252`), on a bare install too. So the managed tests' check for "service manager" (`crates/flume/tests/commands.rs:1976-1979`, `:2133-2136`) cannot tell a managed refusal from another.
- **`watch_state`.** It skips `flume.log`, not `host.log` (`served.rs:1195-1223`), so each line that a command-started flume host writes moves each status subscription.
- **`AgentStarted`'s `env`.** The schema takes any string of up to 100 characters (`AgentStarted.schema.json:50-56`), with no digest's pattern.
- **`flume tidy` naming no place.** It commits no `TidyAsked` (`machine/mod.rs:127`, `tidy.rs:36-42`).
- **An undo's branch.** Its removal ignores `Refused` and `Kept` (`held.rs:757-759`), as `main` did.
- **`with_token`.** It (`crates/flume-core/src/deliveries.rs:326-328`) is now `held()` alone.
- **The state reference.** It keeps lines about a place that an earlier release launched (`site/src/content/docs/reference/state.md:263`, `:274`, `:310`, `:375`, `:384`, `:392`, `:408`), which task 10.28 names.

## What holds

The four reviewers of this stage read every requirement and scenario of the 17 deltas against the code.

- **The last verify's findings are fixed:**
  - a launch and a stop-short asked again under their id (`machine/mod.rs:466-468`, `:582-595`);
  - the eleven numbered lines it named;
  - the wait's comments in `wait.rs`;
  - the token line of the state reference;
  - `ChartSessionsRecorded` gone from the design and the tasks;
  - decisions 4 and 9 of `design.md`;
  - `FixKind` in `Materials` in the delta;
  - "A retry of a working stage";
  - "A stop's close beside the task";
  - "A stop and a retry at once";
  - "Through a fix's life";
  - "A launch's materials";
  - "A message while the agent's hooks go over the socket";
  - "A refused place before a good one", as the fakes run it;
  - "A place set up by its events";
  - "Two answers at once";
  - "A fix's launch run again" takes the place that stands;
  - a tick's `ChartTicked` before its `EffectBegun`;
  - the fake agent's deliver;
  - the places in order of their ids.
- **Deltas that hold whole:**
  - `host-configuration` and `host-module`;
  - `drive-store-schema`, but for the path in `EffectFailed`;
  - `deliveries`'s one shared reading;
  - `statechart-kinds`;
  - `seam-fakes`;
  - `command-line`'s requirements;
  - and `held-state`'s, but for "A document written before".
- **The removed requirements' code is gone.** That includes the compare step, the held-state documents, `NoticeClaim` and the store seam's document of a place.

## Not archived

The change stays at `openspec/changes/each-place-is-a-state-machine-built-from-its-events/`. Nothing of its specs was written to `openspec/specs/`.
