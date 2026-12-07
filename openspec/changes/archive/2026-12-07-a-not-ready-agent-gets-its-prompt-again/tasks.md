# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The herdr profile

- [x] 1.1 The send and the watched send make a call that herdr answers `agent_not_ready` again a second later, the pane found again first, while the agent runs in its pane and within the start's bound from the hand-off's first call; past the bound, or once the agent has ended, they refuse in herdr's words, naming which; the held input is cleared once. Check: `sluice exec main -- moon run flume:lint`.
- [x] 1.2 The unit tests `a_prompt_herdr_reads_not_ready_once_is_handed_off_again_and_taken`, `a_clearing_herdr_reads_not_ready_is_made_again_before_the_prompt`, `a_prompt_herdr_reads_not_ready_past_the_start_bound_is_refused_in_its_words`, `a_prompt_to_an_agent_that_ended_while_not_ready_is_refused_naming_it` and `every_other_answer_of_the_hand_off_reads_as_before` pass. Check: `sluice exec main -- moon run flume:test`.

## 2. The core

- [x] 2.1 A plain sending is held at the time the terminal answered that it took it. Check: `sluice exec main -- moon run core:lint`.
- [x] 2.2 The unit tests `a_stage_whose_prompt_herdr_reads_not_ready_once_begins`, `a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking` and `a_stage_whose_prompt_herdr_reads_not_ready_past_the_start_bound_is_never_begun` pass, and the core's and the conformance suite's tests still pass. Check: `sluice exec main -- moon run flume:test core:test conformance:test`.

## 3. The spec

- [x] 3.1 The change's deltas validate and archive cleanly. Check: `sluice exec main -- moon run root:changes`.
