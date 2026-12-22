# Spec Delta

## ADDED Requirements

### Requirement: The terminal's open answers unanswered where a call of it went unanswered

The terminal seam's open and run SHALL answer unanswered, with the call and its bound in words, where the terminal gave a call of it no answer in time, and SHALL NOT answer refused then. After it, the seam's state, close and watch for that identity SHALL answer for what the open left: unknown until the terminal answers, what was found once it is found, and gone once nothing of it runs (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: An open with no answer

- **WHEN** the terminal seam's scenario `terminal: an open with no answer is unanswered and answers for what it left` runs against the fake terminal, scripted to give an open no answer and to bring its agent up later
- **THEN** the open answers unanswered with words, the state reads unknown and the watch is out of reach before the agent is up, and after it the state reads the agent, the close ends it and the watch hears its exit

### Requirement: The held start keeps its unanswered open

A held start whose open went unanswered SHALL hold `unanswered`, the terminal's words of it, left out while there is none; a start written before SHALL read with none (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A start with an unanswered open

- **WHEN** the unit test `a_start_whose_open_went_unanswered_round_trips` writes and reads a start with `unanswered`, one without, and one written before the field existed
- **THEN** each reads back unchanged, and the last two hold no `unanswered` in their JSON and read with none

### Requirement: The type of an end for an agent that outlives its start

The held state SHALL hold an end `of` `outlives`, with its stage, its start's number and `since`, when a settle first read the agent not quiet past its start's close. It SHALL key as `outlives/<stage>/<start>`, a stage's path kept whole in it (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An outlives end and its key

- **WHEN** the unit test `an_outlives_end_reads_back` writes and reads such an end of `code`'s start 2 and one of the stage `talk/ease`, and the unit test `a_key_in_another_form_is_refused` reads `outlives/construct`, `outlives//1` and `outlives/construct/01`
- **THEN** each end reads back unchanged, the first keys as `outlives/code/2`, the second key names the stage `talk/ease`, and each of the three other keys is refused naming the forms a key takes
