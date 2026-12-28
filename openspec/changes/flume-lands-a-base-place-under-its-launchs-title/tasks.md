# Tasks

No task runs a test, a browser or the gate: each names the tests to write, and the whole tests run on another computer before the branch goes to main. `<base>` is the branch that the place running a task was cut from and lands on. Each task ends with one commit of its code, its tests and its tick.

## 1. A base place's subject

- [x] 1.1 `crates/flume-core/src/subject.rs` makes a base place's subject from its title (designs 1 and 2), and `subject_of` in `submit.rs` gives it for a base place, and none where the launch gave no title. The docs at the head of both files, of `subject_of`, and of `SubmissionOf::subject` in `crates/flume-seams/src/merge_queue.rs` say so. Write the unit test `a_base_places_title_lands_as_a_chore_of_a_bolt` in `subject.rs`: a title with no type, `feat: ` and `fix(gate)!: ` titles kept whole, and `Fix: one`, which is no type. Done when the commit holds the code and the test.
- [x] 1.2 `crates/flume-conformance/src/engine/titles.rs` holds the engine's scenarios of `place-submitter`'s delta: "titles: a base place is submitted under its launch's title", by a retry and by a request to merge, on the default branch and on another; "titles: a base place with no title gives no subject"; and "titles: a take of a base place gives no subject". They take the place of "titles: a base place gives no subject", and `titles_are_kept_and_submitted` runs them with the rest of the file. The docs at the head of the file say so. Done when the commit holds the three scenarios.
- [x] 1.3 In `crates/flume/src/profiles/merge_queue/sluice/`, `a_submit_names_its_subject_and_a_take_none` of `mod.rs` also submits a base place by name under `chore(bolt): people sign in with a passkey`, and the docs at the head of `ask.rs` say that a base place's submission names its subject where it has one. `a_base_places_branch_over_a_scratch_repository` in `crates/flume/tests/profiles/tools/merge_queue_sluice.rs` submits `train/a` under that subject and asserts that the first line of the landing commit on main contains it. Done when the commit holds both tests.

## 2. The words of a launch

- [ ] 2.1 The help of `--title` in `crates/flume/src/commands/mod.rs` and the description of `title` in `mcp.rs` say what `command-line`'s delta asks for, in words for any host's operator. Write the unit test `a_titles_help_says_what_a_base_place_lands_under`, which reads both. Done when the commit holds the words and the test.
- [ ] 2.2 The site says it. In `guides/merge-queue.md`, "The line a place lands under" gives a base place's line, its type, a title with a type of its own and the launch with no title, with a row of the table for a bolt with a title and one for a bolt without; "Launching one, and the places on its branch" launches `train--spring` with a `--title` that says its goal. `reference/commands.md` says it at `--title`, and `guides/kinds.mdx` says at `lands_as` that a base place's title takes `chore(bolt)` instead. Done when each of the three pages says it and no page says that a base place never gives a line.

## 3. The last look

- [ ] 3.1 Format by itself with `devenv shell -- cargo fmt --all`, then run the lint and the type check of the crates changed, once, in one run: `sluice exec <base> -- moon run seams:lint core:lint conformance:lint flume:lint`. Clippy compiles every target of each crate, so it is their type check too. Done when both pass and the commit holds what they changed.
