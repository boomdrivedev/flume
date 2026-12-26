# Verify

The checks pass, OpenSpec finds the change whole, and the work meets each requirement. One scenario, the landing through the pinned sluice, was read and not run at this stage.

## The repository's checks

`sluice exec bolt/flume-next`, run once at `0d874635ef` against `bolt/flume-next` at `eb641c6`: `passed: 24 tasks`, `recorded 24 results under their keys for 0d87463`.

- Tests passed: seams 212, core 285, fakes 120, conformance 73, flume 1504 with 2 ignored, `plugin-claude:test`, `nix:test` and `root:fence`.
- Every format, lint and typecheck task that the change affects passed, with `root:openspec`, `plugin-claude:validate` and `site:build`.
- sluice left out `site:release`, which runs only in its pool `forge`.
- `check-tools` is in no gate, so it did not run.

## OpenSpec

- `openspec instructions apply --change each-piece-of-work-lands-under-a-plain-title --json`: 12 tasks, 12 complete, 0 remaining.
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

The last is a test of the `check-tools` layer. `flume:lint` compiled it with every feature. It submits under the scenario's subject and holds that the landing commit's first line contains it, as the scenario asks. Task 2.4, which names it as its check, is marked done.

Read in the code, beside the tests:

- `flume launch --help` says what the requirement asks for: the line the work lands under, the name in words where none is given, and that a title with its own type keeps it.
- The default branch is read only for a fix whose title has no type of its own, from this host's copy, with no call to a remote.
- The work follows the design's six decisions and touches no file under `crates/flume/src/profiles/kinds/weir/own/`.
