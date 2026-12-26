# Verification

## For the person who decides on the merge

**The work holds, with 15 known points. None of them loses work, stops something for good, lets a failed check through or leaks.**

**What becomes different for whoever uses Flume**

- Flume keeps its place through a stop. Where `flume host` stops in the middle of something, it looks at what was done when it starts again, and does the rest once.
- Places no longer wait for each other. A slow merge or a slow start in one place holds up no other place.
- `flume host` does the work of the commands. A command goes on where its terminal closes, and asking twice does it once. Where no `flume host` runs, a command that changes something refuses and changes nothing.
- An agent's end reaches the one who started it also while the cloud is away.
- Work can no longer be put on hold. `flume hold`, `--hold` and `--hold-submission` are gone. Work that does not run says what it waits for.
- A launch can carry an id of its caller's, so that asking again makes no second place.

**What each computer has to do at the switch**

Nothing runs differently on any computer until its switch. At the switch, each computer:

1. finishes or drops its open places, and has nothing queued to merge;
2. has the state of the old Flume removed by hand, since the new one starts empty and converts nothing;
3. names the new version, installs it, and runs `flume host`.

Going back means installing the version before, which cannot read what the new one wrote.

Main will write records in a new form that production can't read yet. No computer gets this version before the switch, because each one names its version by hand. One of your rules says main should wait for production; that starts to hold with the first production deploy that reads the new form.

Flume's site will describe the new tool while every computer still runs the old one.

**What is not in it**

- The 15 known points, listed below: 7 where the code falls short of its text, 6 where a test is missing, and 2 smaller ones. They are mended after the merge.
- Put off until Flume is on main: an answer that names the work that comes first, a base place that waits on its units by name, a launch that finds its own earlier branch by itself, and a kept branch that moves aside.
- Moving open places from the old version to the new one.
- A full run of the checks on the final commit. The one full run had failures. Their causes were found and removed, and the full run was not repeated here. The next section says which.

The first landing came back with two tests that the load of the computer had failed, and both passed alone.

**Outcome: holds, with known points.** None of the known points loses work, stops something for good, lets a failed check through or leaks, as the planner ruled. They stand below.

## The whole checks

`sluice exec bolt/flume-keeps-every-fact-of-a-place-in-its-store` ran once, at 2aca1b571b against fdd20892e1, and exited 1: 40 tasks completed, 4 failed, 2 were skipped. It left out `site:release`, which runs only in forge.

| failed | its words | cause |
|---|---|---|
| `root:format` | `cases.rs` and `doors.rs` of `crates/flume/tests/end_to_end/event_forms/`: "file has changed", "unexpected changes detected" | Their `#[rustfmt::skip]` stood in `mod.rs`, which rustfmt does not read when treefmt gives it each file. Mended by 7db3e7dca2, see below. |
| `events:schema-generated`, `host-socket:schema-generated` | "weir could not check the schema: /nix/store/iclxn793cp30j4js5bb69wy1icn61qpl-schemas-v10/stores/flume cannot be read: No such file or directory" (and `/sockets/flume-host`) | `devenv.local.nix`, below |
| `flume:test` | 629 passed, 5 failed, 2 ignored. Each of the 5, all of `profiles::drive_livestore`, reads a schema at the same missing path: `a_place_reads_as_places_gives_it_in_version_10`, `a_signed_move_that_the_sync_brings`, `the_profile_reads_its_launch_and_end_events_after_a_number`, `the_tables_give_what_the_events_mean`, `the_tables_give_what_the_events_mean_in_version_10` | the same |

`events:test` and `host-socket:test` were skipped, since each depends on a task that failed. They are not shown at this head.

**`devenv.local.nix`** was a file of this place that git ignores. It forced `FLUME_PUBLISHED_SCHEMAS` to a local schema set that is gone from the Nix store, where 4b04e9a0c1 pins the published set. The three failures of the schemas come from it alone. The file is deleted. By the planner's word, the same checks are green on a clean checkout on the Mac Studio. They have not run again in this place.

### The layout commit

At the planner's word, 7db3e7dca2 has the two files as treefmt writes them, and takes the two skips out of `mod.rs`. By their tokens, the files differ from before in braces and commas alone. `treefmt --ci` in a clean copy, outside the devenv shell, exits 0: 767 files, 0 changed. The test crate `end_to_end` compiles. The whole checks have not run at this commit.

**A fault of the check, for after the merge:** entering the devenv shell runs treefmt over the tree first. A format check that runs in the shell can so read files that the shell has just mended, and pass where the committed files fail.

## OpenSpec

- `openspec instructions apply --change … --json`: `all_done`, 64 of 64 tasks.
- `openspec validate … --strict`: valid.
- `openspec archive … --yes`: archived, its specs applied (154 added, 157 modified, 111 removed).

Task 3.6 is marked done and does not hold as written, which is point 7 below. Tasks 1.7, 2.8, 3.8, 4.8, 5.20, 6.10 and 7.6 cite the whole run, whose failures are those above.

## The specs against the work

How this was read: each of the 420 requirements was taken up, and each test or engine scenario that a scenario quotes was found to exist. The code of the main paths was read. Many scenarios were matched to a test by its name and not by its body. The points below were read in the code, and none was reproduced by a run.

## Known, and mended on flume-next after the merge

Points 2 and 4 are the first two to be mended there.

### The code falls short of the spec

1. **claude-code-plugin, "A hook with no record file leaves nothing".** With no `FLUME_RECORD` a hook "SHALL … ask flume host nothing". `hook_asking` (`crates/flume/src/profiles/agent/claude/hook.rs:767`) never looks for the record file, so `status-line`, `stop`, `stop-failure` and `pre-tool-use` still ask. The test runs SessionStart and UserPromptSubmit alone. In a session that flume did not start, SessionStart asks by design, so the requirement's words are also too wide.
2. **settling, "A place that landed leaves no submission open in the log".** Where the branch lands while a submit is asked:
   - `StaysOpen` (`crates/flume-core/src/machine/asks/merges.rs:514`) does not call `landing_ends`, as `SubmitAnswered` does, so the submission gets no `SubmissionEnded`.
   - A refused submit is counted by `WorkOver` with `SubmitCounted`, which keeps nothing where the place is no longer live. `submitting` stays set, and the removal waits for the act's limit of 10 minutes.
3. **caller-waits and end-delivery, the stop-short that a stall and the inbox name.** `stop_short_waited` (`crates/flume-core/src/held.rs:766`) reads `held.current` alone, while `chart_waiting_on` (`status.rs:1300`) takes the first session that waits. In a statechart place whose first session stopped short while a later one works, neither gives the stop-short's words, key or role. The base had this too.
4. **question-moves, "A tidied place that records a move SHALL stay on the host".** A second drop of a tidied place (`drop_for`, `crates/flume-core/src/acts.rs:919`) lets go of it without a look at `done_moves`, as `settle_tidied` has. A move that was taken can then be answered not done. The base had this too.
5. **clause-coverage, "The suite selects the store's events by their generated names".** Scenarios spell names, or parts of them, and select by them: `decisions.rs:109`, `goings.rs:82`, `cloud_order.rs:87`, `drive_store.rs:3356`, `base_places.rs:3474`, `deliveries.rs:645`, and by the same reading `held_state.rs:59`, `statecharts.rs:488`, `tidying.rs:234`, `open_sessions.rs:772`, `world.rs:284`, `settling.rs:1166` and `requests.rs:1345`, all in `crates/flume-conformance/src/engine/`.
6. **stage-runs, REMOVED "A report is read in the place's own folder".** `report_path` (`crates/flume-core/src/start.rs:386`) still reads a report inside the place, and a scenario of `stage_runs.rs` holds it.
7. **Task 3.6.** `site/src/content/docs/reference/commands.md:109` and `:307` name a hold's words.

### No test that holds the whole scenario was found

- drive-stores: "A stage that waits again", and "A store that cannot be read" with a second drive that reads.
- drive-stores, "A place is written only to a store that takes version 10": a turn through the queues has no check of its own. Every store opens at versions 1 to 10, so nothing reaches it today.
- deliveries: "An end the cloud has not confirmed".
- caller-acts: "No answer" and "A long submit" are tested over a submit client, not a command.
- command-line: "Fifty places within a second", "A dropped place listed only with --all", "A fix under the printed command, outside any repository", "A place named from inside it", "A place made in the repository's directory, named by its kind and name" and "A store that is not open".

### Smaller

- Comments that still speak of a hold or an old form: `signals_between` in `telemetry.rs`, `state_words` in `line.rs`, `waiting_words` in `wait.rs`, `moves_now` in `drive.rs`, `conclude_ready` in `launch.rs`, and `drive_livestore.rs:181`, which says versions 1 to 9.
- seam-contracts, REMOVED "The types read an earlier version's affinity choices as written" says that no type carries an affinity. `AccountFrom::Affinity` and `StreamFrom::Intent` stand.
