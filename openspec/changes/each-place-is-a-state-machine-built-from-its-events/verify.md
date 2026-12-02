# Verify

This report checks the change at `4858a119`, on `change/each-place-is-a-state-machine-built-from-its-events`, cut from `main` at `644664f1`.

**Verdict.** The work falls short, so the change is not archived.

- **The whole checks fail.** Three tasks fail:
  - `conformance:coverage`: a scenario of the suite cites no clause.
  - `flume:tools`: the walkthrough `a_fix_on_a_stream_under_rex_lands_through_the_binary` never ends, and the run is cut at 25 minutes.
  - `flume:test`: `drive_livestore::a_restart_runs_each_open_effect_again` cannot open the store again.
- **OpenSpec.** It reads all 127 tasks done, and the change is valid under `--strict`.
- **Requirements.** The code does not meet some requirements of `caller-acts`, `place-machine`, `drive-stores` and `drive-store-schema`. The deltas, `design.md` and the code disagree in four places.
- **Scenarios.** Some scenarios are not held as written by their tests.
- **Pages.** Three passages still say that a command settles first.

The sections below name each finding. The change goes back to its code stage with them.

## The whole checks

`sluice exec main` ran once on the branch as it stood, at `4858a119`. It exited 1, its last word "timed out".

`main` stood at `d4a499b`, and sluice ran the checks that the branch's own changes affect since `644664f`.

**The first run** ended "Tasks: 36 completed (24 cached), 1 failed, 1 skipped" and "Time: 24m 59s 766ms (interrupted)".

- **`conformance:coverage` failed.** It printed: "1 problems with the suite's citations of the statement at 3a3b287: the scenario "place machine: a drop and the place's launch, each asked again under its id once the drop removed the place, commit nothing and make nothing, the drop answered as the first was and the launch launched" cites nothing".
- **`flume:tools` did not end.**
  - It ran 152 tests, and 151 of them passed.
  - `walkthroughs::a_fix_on_a_stream_under_rex_lands_through_the_binary` printed "has been running for over 60 seconds" about two minutes in, and never ended.
  - The run was cut at "24m 51s 487ms", at the branch's 25-minute limit.

**The replay.** sluice then printed: "replayed with no result sluice recorded: conformance:lint, conformance:test, core:lint, core:test, events:lint, events:test, fakes:lint, fakes:test, flume:lint, flume:test, seams:lint, seams:test, site:build; running them again". That run ended "Tasks: 13 completed, 1 failed".

- **`flume:test` failed**, in `--test profiles`: "test result: FAILED. 228 passed; 1 failed".
- **The failing test** is `drive_livestore::a_restart_runs_each_open_effect_again`. It panicked at `crates/flume/tests/profiles/drive_livestore.rs:840:10` with: "the store opens again: "flume's store at …/state/flume/stores/flume_local: another leader holds its lock …/stores/flume_local/leader.lock"".
- **What the test printed before it.** flume host printed "settled 1 place(s) where something was pending" and "stopped", so the store's leader lock outlived the stop of the flume host before it.

| Task | Result |
|---|---|
| `conformance:coverage` | **failed**: a scenario of the suite cites no clause, as above |
| `flume:tools` | **did not end**: 151 of 152 passed; `a_fix_on_a_stream_under_rex_lands_through_the_binary` hung until the 25-minute limit |
| `flume:test` | **failed**: `drive_livestore::a_restart_runs_each_open_effect_again`, as above; every other test target passed |
| `root:changes` | passed: "changes: 1 open, each valid under openspec validate --strict and archiving to specs that are", as the log holds it |
| `events:test` | passed |
| `seams:test` | 140 passed |
| `fakes:test` | 73 passed |
| `core:test` | 89 passed |
| `conformance:test` | every test target passed: the engine's 12 modules, the seams' 16 and the suite's own |
| `nix:test` | "every case holds" |
| `plugin-claude:test` | 22 pass, 0 fail |
| the format and lint tasks of every project; `nix:typecheck`, `plugin-claude:typecheck`, `plugin-claude:validate`, `plugin-herdr:lint`, `plugin-herdr:manifest`, `plugin-herdr:test`, `site:build`, `root:format`, `root:layers`, `root:targets` and `root:versions` | passed |

## OpenSpec

- `openspec instructions apply --change each-place-is-a-state-machine-built-from-its-events --json`: `all_done`, 127 of 127 tasks ticked.
- `openspec validate each-place-is-a-state-machine-built-from-its-events --strict`: "Change 'each-place-is-a-state-machine-built-from-its-events' is valid".

## Findings for the code stage

### Requirements the code does not meet

#### `caller-acts`, "An answer is claimed before it is typed"

A retry that joins a close begun for another reason never records its answer and never lets its claim go.

- **The delta:** "It SHALL commit the claim's release where its answer is not recorded."
- **The claim.** A retry naming its key, carried by a fresh agent, claims the answer (`crates/flume-core/src/acts.rs:312-318`). It then calls `end_agent_at(..., CloseFor::Retry)`. On `Ok(Some(closing))` it keeps the claim with `claimed.stand()` and awaits that close (`acts.rs:331-336`).
- **The joined close.** `close_for` returns the key of any close of the same start already open, whatever it was begun for (`crates/flume-core/src/close.rs:41-43`).
- **The conclusion.** Only `CloseFor::Retry` reaches `retried`, which records the answer or lets the claim go (`close.rs:220-222`). A close for a let-go, a stop, a hibernation, a delivery or a session concludes through `let_go_closed`, `stop_hibernated`, `hibernation_closed` and the like (`close.rs:84-110`), and none of them touches the claim.
- **A path that reaches it.** A settle lets go of an agent kept open past its time and begins its close (`crates/flume-core/src/open_sessions.rs:258`). Once the let-go is recorded, `kept_open_at` gives none (`open_sessions.rs:54`). So a retry naming the key takes the fresh-agent path and joins the let-go's close.
- **The outcome.**
  - The answer is never recorded, and no fresh agent starts.
  - The retry is answered once the close ends.
  - The claim stands until its bound, so the next answer naming the key is refused as being taken.
- **This also breaks** `place-machine`, "Two acts on one place are decided in turn": the retry, decided second, is lost, and the place stands as the first act left it.
- **The test.** `a_fresh_agents_answer_claimed_across_its_close` (`crates/flume-conformance/src/engine/caller_acts.rs:984-1048`) covers only the retry's own close.
- **Fix:** where `end_agent_at` gives a close begun for another reason, let the claim go and refuse the retry, or run the retry once that close is concluded. Test it with a let-go's close open first.

#### `place-machine`, "Every side effect runs beside its place's task"

An act is answered before the effects that its conclusions began have ended.

- **The delta:** "flume host SHALL answer an act once each side effect it began, and each one its conclusions began, has ended." Decision 7 of `design.md` names a place's removal among them.
- **A tidied place's removal.**
  - `tidy_ended` commits `PlaceTidied` through `keep_for_ends` before it begins the removal (`crates/flume-core/src/tidy.rs:454-462`).
  - `awaited_in` reads the place by its location (`crates/flume-core/src/hand.rs:514`). That read is `None` for a tidied place, so the check of what still runs is skipped (`hand.rs:515-521`), and the drop is answered at once.
  - `ended()` in `crates/flume/src/served.rs:615-618` reads the place the same way.
  - So `EffectAct::Remove` in `chained` catches only an undo's removal. `a_drops_tidy_beside_the_task` (`crates/flume-conformance/src/engine/place_machine.rs:423-476`) gets the drop's answer with the removal and the batches its tidy began never run.
- **Effects that `chained` leaves out** (`hand.rs:667-679`):
  - a trust answer, begun by a start's conclusion (`crates/flume-core/src/deliver.rs:104-105`);
  - a batch, begun by `tidy_ended` (`tidy.rs:454`);
  - a confirm, begun by a submit's conclusion (`crates/flume-core/src/submit.rs:479-484`).
- **Fix:** read the awaited place by its id in the store, not its location. Wait on a trust answer, a batch and a confirm too, or narrow the delta.

#### `place-machine`, "A tidy ends with its report"

A drop or a done asked while a tidy runs does not await that tidy.

- **The delta:** "one asked while a tidy runs SHALL await that tidy and begin none".
- **The code.**
  - `answer_again` calls `tidied_answer` (`crates/flume-core/src/machine/mod.rs:613-620`).
  - `tidied_answer` gives `awaited_in` (`:628-638`), and `awaited_in` gives `None` while the tidy runs.
  - The fallback `.unwrap_or_else(|| self.answer_of(request))` then answers at once, with the status as it stands and an empty tidy report (`:645-666`).
  - Only a tidy request awaits (`tidy.rs:166-176`).
- **The test.** The scenario's test calls `engine.drop_place` and `engine.tidy` directly (`place_machine.rs:427`, `:443`), never through `ask`.
- **Fix:** where `tidied_answer` finds the tidy running, answer `Awaiting` with its key.

#### `place-machine`, "Each request carries an id and is committed once"

Not every request asked again is answered as the first was.

- **The delta:** a request asked again under its id, "the place standing, tidied or removed, SHALL be answered as the first was, from the outcomes its events hold, and SHALL commit nothing".
- **Most requests are answered from the place's state now.** Only a launch, a drop, a done, a tidy and a stop-short read their outcomes. Every other request falls to `answer_of`, then `acted`, which gives the status as it stands (`machine/mod.rs:622`, `:668`).
  - A retry whose agent was not opened (`hand.rs:731-745`) or whose close failed (`:711-721`) was refused the first time. Asked again, it is answered `Acted`.
  - A message whose hand failed is answered the same way.
- **A tidy asked again can change its answer's kind.**
  - Where the first tidy kept a live place without beginning a tidy (`tidy.rs:193`), its answer was `Tidied` with the place kept.
  - Asked again, it is answered `Acted` as a drop, since `Request::act` maps a tidy to `Act::Drop` (`machine/mod.rs:138`).
  - `tidied_answer` also reads the place's last tidy (`:632-637`), not the one this request began.
- **The place is found by its location before the request's id** (`ask`, `machine/mod.rs:466-468`). Where a new place stands at the location, a drop or a retry asked again is decided against that place and acts on it.
- **A stop-short asked again names another place** (`machine/mod.rs:613`, `state.place.id`). The first answer named the location (`crates/flume-core/src/agent_acts.rs:140`).
  - Once the place is tidied, it names `<location>@<at>`.
  - Once it is removed, it names nothing, since the folder that holds the location's material is gone (`crates/flume-core/src/held.rs:861`, `:186-191`).
- **Fix:** find the place by the request's id first (`holding`), answer every request asked again from its events, and answer a tidy as a tidy.

#### `drive-store-schema`, "No event carries a path or a repository's content", and `place-machine`, "A place's materials stay on its host by their digest"

Host paths still reach events.

- **The deltas:** "No event of the schema SHALL carry a path on the host", and a path on the host "SHALL be a material".
- **What is fixed.** `unpathed` (`held.rs:646-663`) replaces the place's location and its own folder in the words of an `EffectFailed` concluded through `end_effect` (`held.rs:636`). "A make that fails" holds that none of its events names the location.
- **What is not:**
  - **A hand's failure.** `conclude_hand` commits through `act_on` (`hand.rs:351`), never through `unpathed`. Its `EffectFailed` says "the stage {} of {place} moved on before its answer was recorded" (`hand.rs:396-402`), and `place` is the `PlaceId`, the location (`crates/flume-seams/src/lib.rs:78-89`). The hand's other failures go out unchanged too (`hand.rs:390`), the terminal's words among them.
  - **Events other than `EffectFailed`.** `unpathed` returns them unchanged (`held.rs:647-649`):
    - `AgentNotOpened`'s failure: "{path} could not be written" (`crates/flume-core/src/start.rs:1212`), or "outside the place's folder {folder}" (`start.rs:1303`).
    - `TidyEnded`'s branch reason: "{repository} binds no merge queue to close it" (`tidy.rs:370-375`).
    - `TidyEnded`'s kept teardown words (`tidy.rs:355-356`): the git profile names the checkout's location (`crates/flume/src/profiles/place/git_worktree/mod.rs:804-807`, `:848-851`).
    - `FixRefused`'s reason: "the place {id} was removed while it was made" or "was not made" (`crates/flume-core/src/launch.rs:707`, `:723`, `:727`), `id` the fix's location.
  - **The repository's folder.** `unpathed` never replaces it, and seam words name it: for example `git_worktree/mod.rs:555`, "the common git directory of {repository}".
- **The tests.** Only "A make that fails" checks for a path (`place_machine.rs:626-635`).
- **Fix:** scrub every words field of every event as it is committed, the repository's folder among them. Test a hand's failure and a tidy kept by its teardown.

#### `drive-stores`, "One refused place holds back no other"

A refused launch or removal is answered in the store's words alone.

- **The delta:** "The refused act SHALL be answered with the store's words, naming its place."
- **What is fixed.** Every commit through `commit_carried` names its place (`held.rs:545-552`).
- **What is not:**
  - **A launch.** Its `LaunchAsked` commit maps the refusal to the store's words alone (`held.rs:333-335`), and the launch is refused with them (`launch.rs:53`, `:1099`).
  - **A removal.** The `PlaceRemoved` commit does the same (`held.rs:853-858`).
  - The LiveStore profile's own words name no place (`crates/flume/src/profiles/drive/livestore.rs:139-145`, `:304`).
- **The test.** It refuses a retry alone (`place_machine.rs:2207-2245`).
- **Fix:** name the place in every refused commit's answer, through one helper.

#### `place-machine`, "Each side effect begins with an event and commits its outcome"

A removal can leave another effect with no outcome.

- **The delta:** "It SHALL commit its outcome as an event once it ends."
- **The code.**
  - `tidy_ended` hands the place's batches (`tidy.rs:454`), then begins the removal (`:462`).
  - `remove` looks only for an open removal (`held.rs:744-750`), not for other open effects.
  - Where `PlaceRemoved` is committed while a batch of the place is open, its `BatchHanded` cannot be concluded, since `end_effect` needs the place's state (`held.rs:632`).
- **Fix:** begin the removal only once no other effect of the place is open.

### The deltas, the design and the code disagree

- **The drive store's operations.**
  - `seam-contracts`'s "The drive store's operations" (`specs/seam-contracts/spec.md:17`) names neither `at` nor `asked`.
  - `design.md:216` names `at` but not `asked`.
  - The seam has both (`crates/flume-seams/src/drive.rs:30-41`), and `place-machine`'s request asked again rests on `asked`. Only task 10.65 names it.
  - The suite's scenario "drive store: a request found by its id, its place removed, and none for an id no event holds" (`crates/flume-conformance/src/seams/drive.rs:135-139`, `:263-283`) has no delta scenario behind it.
- **A removed place read in the core.** `place-machine`'s "A place's state is built from its events" says "flume SHALL read a place only from the tables that the store builds from its events". `holding` folds a removed place's events itself (`held.rs:176-193`, `HeldState::of`).
- **The reaction's bound.** `place-machine`'s "The machine reacts to each change of a place" says "flume host SHALL react to each change of a place's tables". After `RESTLESS` changes in a row, `run_lane` drops them until another item comes (`crates/flume/src/resident.rs:340`, `:822-829`). `design.md` states the bound; the delta does not.
- **A stop-short asked again.** `design.md:128` says it is answered "with its place's status". The code answers it with none (`machine/mod.rs:613`, `agent_acts.rs:340-347`).
- **A place's own folder.** `store-profile` says the profile "SHALL remove the folder once the place is removed from flume's tables". The order is right now (`held.rs:853-863`), but the folder is removed once only:
  - A failed removal is only logged (`held.rs:861-863`).
  - A stop between the `PlaceRemoved` commit and the removal leaves the folder, and nothing finds it again.
  - `PlaceRemoved.schema.json` says the folder is removed as the removal's outcome, before the event.

### Scenarios not held as written

Each test below exists and passes, but does not hold every clause of its scenario.

- **`place-machine`, "Requests asked again once their place is removed"** (`place_machine.rs:1030-1046`). The WHEN says "a drop removes a place". The test's drop leaves the place tidied with an end pending; its own comment says "its place named as it stands now, tidied". The removed path, `holding` over events up to `PlaceRemoved` with the folder gone, is never run.
- **`place-machine`, "Each kind of side effect open at a restart"** (`place_machine.rs:1424-1429`, `:1864-1884`). The check that no effect of the place is left open reads the place by its location. For the tidy, the place is tidied and that read is `None`, so a removal or a batch left open is not seen.
- **`place-machine`, "A stop and a retry at once"** (`crates/flume/src/resident.rs:1561-1622`). The THEN says "the one decided second". The test asserts only that the outcome matches one of the two orders. It also runs over a lost stage, so no close is joined (see the `caller-acts` finding).
- **`drive-store-profile`, "Each event of a place"** (`crates/flume/tests/profiles/drive_livestore.rs`). The examples of `AgentNotOpened` and `FixRefused` are committed after their effects (`start/…`, `launch-fix/…`) have ended. So the fold (`crates/flume-seams/src/fold.rs:362-365`) and the tables both skip them, and their meanings are never compared. No mirrored scenario reaches either.
- **`stream-terminals`, "Two terminals and no watch"** (`crates/flume-conformance/src/engine/stream_terminals.rs:504-566`). The clause "before it acts" is not asserted: the world drains every task before the drop returns, so the order is not seen.
- **`seam-contracts`, "Round trips".** `a_fix_of_its_base_place_with_its_recipients` still uses `round_trips` (`crates/flume-seams/tests/round_trip.rs:5404`, `:5416`), so `FixOf.place` is compared by its digest alone. `Forecast::Conflict.files` is too (`:5240-5253`). `held_round_trips` (`:17-34`) would read them back filled.

### The pages

Each passage below disagrees with `stream-terminals` ("SHALL send each place where something is pending a settle in that place's own task before it acts, which runs there beside the act") or `end-delivery` ("A wait SHALL settle nothing"):

- `site/src/content/docs/guides/places-and-herdr.mdx:563-564`: "every command of flume's that acts settles the places where something is pending first".
- `site/src/content/docs/guides/merge-queue.md:116-117`: the same sentence.
- `site/src/content/docs/reference/commands.md:687-689`: "the commands that act settle no place first, and `flume wait` leaves the settling to the watch". This implies that a wait settles where no watch is kept, against line 98 of the same page.

### Smaller points

- **Suite names that say what the code no longer does.** `stream_terminals.rs:74` says "a caller's act settles the places where something is pending first". `crates/flume-conformance/src/engine/base_places.rs:216` says "is refused since the place stands", where the scenario now says the launch "finds `mend--spring-1` standing".
- **`flume tidy` naming no place.** It commits a `TidyAsked` on each place it tidies (`tidy.rs:39-42`, `:90-104`), but no test asserts it.

## What holds

The four reviewers of this stage read every requirement and scenario of the 17 deltas against the code, and the findings above were confirmed against it.

- **The last verify's findings that are fixed:**
  - the deliveries delta: each requirement under 500 characters, no numbered citation, and the shared reading a requirement of its own with its scenario;
  - 10.44's check prints nothing, and no delta cites a clause by number;
  - "A document written before", its test restored (`crates/flume/tests/profiles/store_state_dir.rs:150-195`);
  - `callers-and-holds.md`, `commands.md:90-98` and `state.md` say a wait settles nothing;
  - `stream-terminals`: the delta says that the settles are sent before the act and run beside it, and `settle_pending` gathers no tidy;
  - "Two terminals and no watch" asserts a place under each terminal;
  - "Attended under any terminal" runs under the host's terminal and a stream's;
  - "A fix's launch run again" takes the place that stands;
  - a fresh agent's answer stands claimed across the retry's own close;
  - a place's own folder is removed after `PlaceRemoved`, and a restart finds a removal it cut;
  - "A make that fails" compares its events whole and none names the location;
  - a close's `for` names a reason alone, and the delta says so;
  - "One stop-short asked twice" compares the answers whole;
  - a make and a tidy open at a restart are counted run again by their seam's calls;
  - "A held state with own settings" reads `env` back by name alone, and a base place's `FixKind` is read back;
  - "A commit refused whole" runs whole over the LiveStore profile, whose commit waits for its leader until the store's shutdown;
  - `TrustAnswered`, `BatchHanded` and `PlaceRemoved` follow their effects' beginnings over the LiveStore profile;
  - the managed refusal alone names the service manager;
  - `watch_state` skips `host.log`;
  - `AgentStarted`'s variables are each a digest of 64 hexadecimal digits;
  - `with_token` is gone;
  - the design's event table names `PromptSent`, `TrustAnswered` and `BatchHanded` as outcomes;
  - the comments the last verify named say what the code does.
- **Deltas that hold whole:**
  - `host-configuration` and `host-module`;
  - `deliveries`;
  - `end-delivery`;
  - `base-places`;
  - `statechart-kinds`;
  - `seam-fakes`;
  - `command-line`;
  - `held-state`;
  - `seam-contracts`, but for the drive store's operations and `FixOf`'s round trip;
  - `store-profile`, but for the folder's one removal.
- **The removed requirements' code is gone.** That includes the compare step, the held-state documents, `NoticeClaim`, the store seam's document of a place and the fake store's refusal of a place's writes.

## Not archived

The change stays at `openspec/changes/each-place-is-a-state-machine-built-from-its-events/`. Nothing of its specs was written to `openspec/specs/`.
