# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The seam and the core

- [x] 1.1 The terminal seam's send answers unknown, in the terminal's words, where the terminal gave no answer within its bound once it was handed the text, and the fake's watched send reads it as the turn not seen. Check: `sluice exec main -- moon run seams:lint fakes:lint`.
- [x] 1.2 The core holds a plain sending whose outcome is unknown at the time it stopped waiting on the terminal, reads its receipt within 60 seconds of then, and records no failure and no end for it; a refused sending still reads the stage never begun at once. Check: `sluice exec main -- moon run core:lint`.

## 2. The herdr profile

- [x] 2.1 The profile's runs tells a call herdr ran and did not answer within its bound from one it could not run; the send answers unknown and the watched send the turn not seen where `agent prompt` gave no answer within its bound, and a hand-off that ends before its prompt is refused. Check: `sluice exec main -- moon run flume:lint`.
- [x] 2.2 The unit tests `a_prompt_herdr_does_not_answer_within_its_bound_is_unknown_naming_it`, `a_hand_off_that_ends_before_its_prompt_is_refused`, `a_stage_whose_plain_prompt_herdr_answers_late_begins_on_its_receipt` and `a_stage_whose_plain_prompt_herdr_refuses_is_never_begun` pass, with the hand-off's other tests, and the seams', the core's, the fakes' and the conformance suite's tests still pass. Check: `sluice exec main -- moon run flume:test seams:test core:test fakes:test conformance:test`.

## 3. The spec

- [x] 3.1 The change's deltas validate and archive cleanly. Check: `sluice exec main -- moon run root:changes`.
