# Verify

One of the repository's checks fails, `flume:test`, on the end-to-end test that task 4.1 mended, so the change is not archived. The test waits for the wrong thing, and what it must wait for is named below. OpenSpec finds the change whole, and the work meets each requirement. One scenario, the landing through the pinned sluice, was read and not run at this stage.

## The repository's checks

`sluice exec bolt/flume-next`, run once at `c0192b9554`, exit 1: `Tasks: 24 completed (15 cached), 1 failed`, `failed: flume:test`, `recorded 9 results under their keys for c0192b9`.

The one failure, in the `end_to_end` tests (640 passed, 1 failed, 2 ignored):

```text
---- commands::a_launcher_that_finds_its_start_otherwise_runs_nothing stdout ----
panicked at crates/flume/tests/end_to_end/commands.rs:4415:5:
refused: <the place's folder>/ran/flume:8d73d3c8c4ff:fix--three:code:1/record.json: No such file or directory (os error 2)
```

- The test's `made_start` returns once the held state gives the start's identity. The core holds the identity from the claim of the start, and writes the start's `record.json` after it (`write_files`, `crates/flume-core/src/start.rs`). The test runs the launcher between the two, so the launcher is refused for a file that is not there yet, and not in the words "the secret is not" that the test asks for.
- What mends it is in the test alone: wait, within the same bound, until the file at `record_path` of the start stands too. Every assertion stays, and nothing of flume changes.
- Run alone by its name at `c0192b9554`, through `flume:test-files`, the test passed (1 passed, 15.47 s). It fails where the computer is busy: the load was about 100 during the whole run.
- Every other task that the change affects passed.
- sluice left out `site:release`, which runs only in its pool `forge`. `check-tools` is in no gate, so it did not run.

The last head that passed a whole run is `0d874635ef`, 24 tasks. The whole runs at `453c761c2e` and `c0192b9554` each failed on this one test. No second whole run was started here, by the planner's word of 2026-12-26 on this computer's load; since the whole run, this stage ran only the one test above. The merge queue runs the whole at the landing.

`bolt/flume-next` has since moved to `3317bef5ae`, with fix@3 and chore@3. `git merge-tree` finds no conflict with it, and neither kind gives `lands_as`, so what `flumes_own_change_lands_as_feat` holds stays true.

## OpenSpec

- `openspec instructions apply --change each-piece-of-work-lands-under-a-plain-title --json`: 14 tasks, 14 complete, 0 remaining. Task 4.1 is marked done, but its wait falls short as above.
- `openspec validate each-piece-of-work-lands-under-a-plain-title --strict`: valid.
- `openspec archive` was not run, since a check fails.

## Requirements and scenarios

The test `titles_are_kept_and_submitted` runs every scenario named "titles: …". Each test below but the last passed in the run above.

| Capability | Scenario | Shown by |
|---|---|---|
| launching | A title kept over a restart | "titles: a place keeps its launch's title" |
| launching | A title that is no line | "titles: a title that is no line refuses the launch" |
| command-line | A title on the command line | `launch_passes_its_title_to_the_core` |
| command-line | A title over MCP | `the_launch_tools_input_takes_a_title` |
| kinds-profile | Both formats, given and left out | `a_kind_gives_what_it_lands_as` |
| kinds-profile | A kind kept by an older flume | `a_kind_kept_with_no_type_reads` |
| place-submitter | A title given and a name in words | "titles: a place is submitted under its type and its title" |
| place-submitter | A base place and its takes | "titles: a base place gives no subject" |
| place-submitter | A place launched by an older flume | "titles: a place launched before titles lands under its name" |
| place-submitter | One fix on each base | "titles: a fix of a bolt lands as a chore" |
| place-submitter | A default branch that cannot be read | "titles: an unread default branch holds no submission" |
| place-submitter | Titles with a type and titles that only look like it | `a_title_with_a_type_of_its_own_is_the_whole_subject` |
| merge-queue-profile | A subject, and none | `a_submit_names_its_subject_and_a_take_none` |
| merge-queue-profile | The landing's line in the pinned sluice | `a_landing_names_its_places_subject`, not run at this stage |

The last is a test of the `check-tools` layer. `flume:lint` compiled it with every feature. It submits under the scenario's subject and holds that the landing commit's first line contains it, as the scenario asks. Task 2.4, which names it as its check, is marked done.

Read in the code, beside the tests:

- `flume launch --help` says what the requirement asks for: the line the work lands under, the name in words where none is given, and that a title with its own type keeps it.
- The default branch is read only for a fix whose title has no type of its own, from this host's copy, with no call to a remote.
- The work follows the design's six decisions and touches no file under `crates/flume/src/profiles/kinds/weir/own/`.
- `flumes_own_change_lands_as_feat`, the check of task 1.5, passed: the kinds profile gives `feat` for change@14 and nothing for flume's other kinds.
