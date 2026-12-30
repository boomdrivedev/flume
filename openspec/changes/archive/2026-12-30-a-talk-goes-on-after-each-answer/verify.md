# Verify: a-talk-goes-on-after-each-answer

The work on `change/a-talk-goes-on-after-each-answer`, at `2ee511c422`, meets each requirement of its specs, as far as reading the code and the tests shows. No test was run at this stage. The runs that are owed are named below.

## The checks

`sluice exec bolt/flume-next` was started once and did not finish. While it ran, the person's word came, passed on by boomdrive-ops: no tests and no whole gate run on this computer. This stage then ended its own run by its process ID (exit 143) and did not start it again.

- All 18 tasks of the run had passed by then, 11 of them from Moon's cache: the format and lint of `events`, `seams`, `core`, `fakes`, `conformance` and `flume`, `events:schema-generated`, `nix:typecheck`, `root:fence`, `root:format`, `root:lint-structure` and `root:openspec`.
- `root:openspec` gave 95 specs valid, and 2 open changes valid, each archiving to specs that pass.
- sluice held no recorded result for the 11 cached tasks and was running them again when the run ended: `core:format`, `core:lint`, `events:format`, `events:lint`, `events:schema-generated`, `fakes:format`, `fakes:lint`, `flume:format`, `root:lint-structure`, `seams:format` and `seams:lint`. **They are owed a recorded run.**

**Tests not run: they run on the Mac Studio on the bolt's newest head.** Owed there are the tests of `events`, `seams`, `core`, `fakes`, `conformance` and `flume`, `site:build`, and the tools layer, `claims_boom` against the pinned boom among it (task 7.3).

## OpenSpec

- `openspec instructions apply --change a-talk-goes-on-after-each-answer --json` reads 35 of 35 tasks done. Tasks whose check is a test run are ticked with that run owed.
- `openspec validate a-talk-goes-on-after-each-answer --strict` gives `Change 'a-talk-goes-on-after-each-answer' is valid`.

## Requirements and scenarios

Each test and scenario that the specs name stands in the tree. These were judged by reading.

- **`elaborations`**: met. `engine/elaborations.rs` holds a scenario for each named one. `PlaceClosed` writes the finish and the end of the running stage in one write, the first close counts, and each later step reads the held state. The host's `member_messages.rs` makes the signed statement again from the event and checks it against the keys that stand.
- **`launch-offers`**: met. `goes_on_here` takes a newer lease in the place's own id. `moves_on` finds a later launch of the elaboration, whose earlier place is dropped with nothing withdrawn.
- **`launching`**: met. `can_propose` refuses each case that "A launch whose stage cannot propose makes nothing" names, and a scenario holds each. The origin is the elaboration's id, else the earlier place's origin, else the place's own id.
- **`proposing-stages`**: met. `ends_by_its_round` decides whether an answer ends more than its round, `keep_untold` and `telling` give each answer once with the next words, and `answers_messages` leaves a stage idle, one that was cut off too. "The words of a stage that proposes" and "The words of a talk" each have a test that holds the words and their order.
- **`sent-notes`**: met. `sent_to` chooses a live place, a later launch, a new place or nobody, and compares entries and no time. `said_before` gives the brief the earlier words and questions.
- **`question-moves`**: met. `asking_back.rs` holds the five named scenarios. An asking back moves no count, since it leaves the start's last ask as it was. `questions.rs` holds steps, a failed step and files to the set.
- **`drive-store-schema`**: met by the five named tests in `events/places.rs`.
- **`claims-profile`**: met by the three named tests in `profiles/claims_boom.rs`. What boom can do is read from `boom wait --help`, once for each build.
- **`seam-contracts`, `seam-fakes` and `start-integrity`**: met by their named scenarios and tests.
