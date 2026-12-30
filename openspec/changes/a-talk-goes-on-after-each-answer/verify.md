# Verify: a-talk-goes-on-after-each-answer

The work on `change/a-talk-goes-on-after-each-answer`, at `46eaa124b2`, falls short of its specs in two requirements, so the change is not archived. Both ask for the kinds of claims that a stage proposes, which no stage declares and no code reads. Every other requirement and scenario is met, as far as reading the code and the tests shows. No test was run at this stage.

## What falls short

`Stage` in `crates/flume-seams/src/kinds.rs` has no field for the kinds of claims that a stage proposes. It says only that a stage delivers `claims`, as `openspec/specs/kinds-profile/spec.md` has it. The claim store's `kinds()` has no caller in `flume-core`. The base, `ee9d01e7f1`, has the same gap in its specs and code. This change's MODIFIED text repeats it, and its archive would write it again.

1. **`launching`, "A launch of a stage that cannot propose is refused whole".** It refuses a launch "where a stage proposes a kind of claim the profile does not keep". `can_propose` in `crates/flume-core/src/launch.rs` refuses a repeating stage, a repository with no claims profile and one that the profile does not serve, and nothing for a kind of claim. The scenario "A kind of claim the store does not keep" (`ruling`) has no test and cannot be written.
2. **`proposing-stages`, "A stage that proposes is told its origin".** The prompt is to give "the kinds of claims the stage proposes", and the scenario "The words of a stage that proposes" expects the kinds `narrative` and `decision`. `proposing_text` in `crates/flume-core/src/prompt.rs` gives no kinds. The scenario's test, `the_words_of_a_stage_that_proposes`, asserts none. Its `conclude` is a talk, whose words in an elaboration do not say that flume waits on the person's round, which the scenario also expects. A stage that delivers claims does get those words.

The code agrees with the kind format, so the delta's text is what to mend:

- In `launching`, take out the clause on a kind of claim, and the scenario "A kind of claim the store does not keep".
- In `proposing-stages`, take out the clause on the kinds of claims and the scenario's kinds. Have the scenario's `conclude` deliver claims, or say what a talk is told, and have its test assert the words that the scenario then names.

## The checks

`sluice exec bolt/flume-next` was started once and did not finish. The person's word, passed on by boomdrive-ops, is that no tests run on this computer, so this stage ended its own run by its process ID (exit 143) while it waited for room on the host. It was not started again.

- `root:openspec` ran and passed: 95 specs valid, and 2 open changes valid, each archiving to specs that pass.
- The other 17 tasks were replayed from Moon's cache as passes: the format and lint of `events`, `seams`, `core`, `fakes`, `conformance` and `flume`, `events:schema-generated`, `nix:typecheck`, `root:fence`, `root:format` and `root:lint-structure`.
- sluice held no recorded result for those 17 and was about to run them again when the run ended. **They are owed a recorded run.**

**Tests not run: they run on the Mac Studio on the bolt's newest head.** Owed there are the tests of `events`, `seams`, `core`, `fakes`, `conformance` and `flume`, `site:build`, and the tools layer, `claims_boom` against the pinned boom among it (task 7.3).

## OpenSpec

- `openspec instructions apply --change a-talk-goes-on-after-each-answer --json` reads 34 of 34 tasks done.
- `openspec validate a-talk-goes-on-after-each-answer --strict` gives `Change 'a-talk-goes-on-after-each-answer' is valid`.

## Requirements and scenarios

Each test and scenario that the specs name stands in the tree. These were judged by reading.

- **`elaborations`**: met. `engine/elaborations.rs` holds a scenario for each named one, over `close_requests.rs`, `elaborations.rs` and `member_messages.rs` of the core. The close and the end of the running stage are one write, the first close counts, and each later step reads the held state. `member_messages.rs` of the host checks the whole signed statement.
- **`launch-offers`**: met. `goes_on_here` takes a newer lease in the place's own id, and `moves_on` finds a later launch of the elaboration, whose earlier place is dropped with nothing withdrawn.
- **`proposing-stages`**: met but for point 2. `ends_by_its_round` decides whether an answer ends more than its round, `keep_untold` and `telling` give each answer once with the next words, and `answers_messages` leaves a stage idle.
- **`launching`**: met but for point 1. `claims_origin` is the elaboration's id, else the earlier place's origin, else the place's own id.
- **`sent-notes`**: met. `sent_to` chooses a live place, a later launch, a new place or nobody, and compares entries and no time.
- **`question-moves`**: met. `asking_back.rs` holds the five named scenarios, and `an_answer_with_steps_and_files_reads_as_text` and `a_set_asked_again_replies_and_follows` the forms.
- **`drive-store-schema`**: met by the five named tests in `events/places.rs`. Only tests write an `ElaborationCloseRequested`.
- **`claims-profile`**: met by the three named tests in `profiles/claims_boom.rs`.
- **`seam-contracts`, `seam-fakes` and `start-integrity`**: met by their named scenarios and tests.
