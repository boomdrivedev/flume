# Verify

Read at `e7349b037d`, against `bolt/flume-next` at `452ae83`. **The work holds, by reading the code, the tests and the documents. The whole gate did not finish in this stage, and its test runs are owed.**

## The checks

`sluice exec bolt/flume-next` was started once and ended by hand, on the person's word of 2026-12-27, passed on by boomdrive-ops, that tests of a next bolt run on the Mac Studio. It exited 130 and gives no verdict, and the merge queue holds no pass of the whole gate from it.

| Check | Outcome before the end |
|---|---|
| `seams:format`, `core:format`, `conformance:format`, `flume:format`, `root:format` | finished with no failure |
| `fakes:lint`, `nix:typecheck`, `root:fence`, `root:openspec` | finished with no failure |
| `seams:lint`, `core:lint`, `conformance:lint`, `flume:lint` | passes replayed from Moon's cache; sluice had no result of its own for them, and was ended before it ran them again |
| Every crate's `test` task, and each other check | no outcome |

**Runs owed, on the Mac Studio on the bolt's newest head:** the whole gate, `sluice exec bolt/flume-next`. In it, these hold the specs of this change:

- `core:test`: `a_base_places_title_lands_as_a_chore_of_a_bolt`.
- `conformance:test`: `titles_are_kept_and_submitted`.
- `flume:test`: `a_submit_names_its_subject_and_a_take_none`, `a_titles_help_says_what_a_base_place_lands_under`, `launch_passes_its_title_to_the_core`, `the_launch_tools_input_takes_a_title`.

Outside every gate, in the layer `check-tools`, run by hand: `a_base_places_branch_over_a_scratch_repository` and `a_landing_names_its_places_subject`. They alone show the landing's line in the pinned sluice.

## OpenSpec

- `openspec instructions apply --json`: 6 of 6 tasks done, state `all_done`. The ticks are the apply stage's.
- `openspec validate --strict`: valid.

## The requirements

Each test and scenario that the specs name exists, and asserts what its scenario says.

| Spec | What the reading found |
|---|---|
| `place-submitter`, a base place under its launch's title | Met. `subject_of` (`crates/flume-core/src/submit.rs`) maps the place's title through `base_place_subject` (`crates/flume-core/src/subject.rs`), which reads neither the kind's type, the base nor the name. No title gives no subject. The scenarios cover a retry onto `main`, a request to merge onto `bolt/old`, a title with a type and a launch with no title, each of a kind that lands as `feat` |
| `place-submitter`, a place under its type and its title | Met. The path of every other place is as it was. The take's scenario asserts one take and no submission |
| `merge-queue-profile` | Met. The profile's code already wrote any subject it was given; the unit test now submits by name with a subject and without one, and the tools test reads the landing commit's first line on the origin |
| `command-line` | Met. The help of `--title` and the `launch` tool's `title` both name `chore(bolt)` and the merge queue's own line, and one test reads both |

The site's three pages say the same, and no page says that a base place never gives a line.

## The claims

- `flume-lands-a-place-under-its-title-and-its-kinds-type@5da0e64a820a`: fits, with each case it names.
- `flume-never-names-a-bolt@a9ad73ec942e`: fits. `bolt` is a word of the subject's scope, and no field, event or command names one.
- `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34`: fits. The help speaks of a base place and the merge queue; `chore(bolt)` is there as the literal type.
