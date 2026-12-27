# Verify

The repository's checks pass, OpenSpec finds the change whole and valid, and the work meets each requirement, so the change is archived. One scenario, the landing through the pinned sluice, was read and not run at this stage.

## The repository's checks

`sluice exec bolt/flume-next`, run once at `64f698f384`, exit 0: `passed: 24 tasks (15 replayed)`, `recorded 9 results under their keys for 64f698f`.

- `flume:test` passed, its `end_to_end` tests with 641 passed, 0 failed, 2 ignored. `a_launcher_that_finds_its_start_otherwise_runs_nothing`, the test of tasks 4.1 and 4.2, is among them.
- sluice left out `site:release`, which runs only in its pool `forge`. `check-tools` is in no gate, so it did not run.

`bolt/flume-next` is at `3317bef5ae`, with fix@3 and chore@3, which this branch does not hold. `git merge-tree` finds no conflict between the two heads before the archive, and neither kind gives `lands_as`, so what `flumes_own_change_lands_as_feat` holds stays true.

## OpenSpec

- `openspec instructions apply --change each-piece-of-work-lands-under-a-plain-title --json`: 15 tasks, all done, state `all_done`.
- `openspec validate each-piece-of-work-lands-under-a-plain-title --strict`: valid.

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

The last is a test of the `check-tools` layer. It submits under the scenario's subject and holds that the landing commit's first line contains it, as the scenario asks. Task 2.4, which names it as its check, is marked done.

Read in the code, beside the tests:

- `flume launch --help` says what the requirement asks for: the line the work lands under, the name in words where none is given, and that a title with its own type keeps it.
- The default branch is read only for a fix whose title has no type of its own, and where it cannot be read the type stays.
- The work follows the design's six decisions and touches no file under `crates/flume/src/profiles/kinds/weir/own/`.
- `flumes_own_change_lands_as_feat`, the check of task 1.5, passed: the kinds profile gives `feat` for change@14 and nothing for flume's other kinds.
- Tasks 4.1 and 4.2 change the test's wait alone. Every assertion of the test stays.
