# Spec Delta

## ADDED Requirements

### Requirement: flume amend takes a whole amendment from a file

`flume amend <place> --amendment <file> --json` SHALL have flume host keep the `unit_amendment` of the file, or of standard input for `-`, whole and unchanged. It SHALL print the published answer alone: `{"answer":"kept","queued":<bool>}` with exit 0, or `"refused"` or `"not_kept"` with its published `reason` and exit 1. The same id again SHALL get the same answer. The argument SHALL stand with none of a person's own words, claims or id.

#### Scenario: Kept, and asked again

- **WHEN** the end-to-end test `amend_keeps_a_whole_amendment_and_answers_in_the_published_form` amends a running place two times with one file whose `made_by` and `follows` name ids
- **THEN** both print `{"answer":"kept","queued":false}` and exit 0, and `flume status <place> --json` gives in `amendments` the file's object once, equal to it

#### Scenario: Work in the merge queue

- **WHEN** the end-to-end test `amend_says_that_queued_work_can_land_without_it` amends a place whose submission the merge queue holds open, once with `--json` and once without
- **THEN** the first prints `{"answer":"kept","queued":true}`, the second says that no agent has the amendment and that the work is in the merge queue and can land without it, and each exits 0

#### Scenario: Work that ended

- **WHEN** the test `amend_keeps_a_whole_amendment_and_answers_in_the_published_form` amends a place that was dropped and is still held
- **THEN** it prints `{"answer":"refused","reason":"ended"}` and exits 1

#### Scenario: A place with no unit

- **WHEN** the same test amends a base place
- **THEN** it prints `{"answer":"not_kept","reason":"no_agent"}` and exits 1, and without `--json` says that a base place runs no agent of a unit

### Requirement: A person gives an amendment of their own by flume amend

`flume amend <place> --claim <name>@<version> --replaces <name>@<version> --change <words> <words>` SHALL keep an amendment that the command makes, the last argument the unit's new words whole. `--claim` and `--replaces` SHALL repeat in pairs. `made_by` SHALL be null, and `follows` the place's newest amendment or null. Flume SHALL draw the id unless `--id` gives it. Without `--json` the answer SHALL give the id, that it is kept, and which agent gets it next.

#### Scenario: A person's amendment

- **WHEN** the end-to-end test `a_person_amends_a_place_and_status_gives_it` amends a place that waits for room, with two claims, and then once more
- **THEN** each exits 0 with its id and says that the first agent gets it in its prompt; status gives both with `made_by` null, the first with `follows` null and the second with the first's id

#### Scenario: The same command with its id again

- **WHEN** the same test runs the second command again with `--id` and the id that it gave
- **THEN** it exits 0 with the same id, and status gives two amendments

### Requirement: flume amend holds its amendment to the published form

The command SHALL refuse, before it asks flume host, an amendment that the published form does not take: a file with a field missing, unknown or past its form, words or a change that are empty or longer than 8000 characters, no claim, a claim that is no name with a version of 12 hexadecimal characters, and a `--claim` without its `--replaces`. The refusal SHALL name the field or the argument and its limit, and SHALL NOT repeat the value.

#### Scenario: Values past the form

- **WHEN** the test `an_amendment_past_its_form_is_refused_at_the_command` gives a file with a field `signed`, a file with no `follows`, empty words, a change of 8001 characters, a claim with no version, and two claims with one replaced version
- **THEN** each is refused naming its field or its argument, and flume host is asked for nothing

### Requirement: A refusal of flume amend that the published answer cannot give is flume's own

Where flume cannot take an amendment for a reason that is no fault of the amendment, such as a place that it does not hold or a store that is behind, `flume amend --json` SHALL print flume's own `refused` answer, with its reason, and exit 1. It SHALL never print such a refusal as one of the published answers.

#### Scenario: A place that flume does not hold

- **WHEN** the end-to-end test `a_refusal_with_no_published_reason_is_flumes_own_answer` amends a place that flume does not hold
- **THEN** it prints an object whose one key is `refused` with the reason, and exits 1

### Requirement: flume store gives each place's amendments

flume host's answer to a `read` ask, which `flume store` prints, SHALL give under `amendments`, for each place of each open store, each amendment that the store keeps for it, whole and in the order kept, as status gives them. It SHALL give them also for a place that was removed, for as long as the store keeps its events.

#### Scenario: A place that was removed

- **WHEN** the end-to-end test `store_gives_the_amendments_of_a_removed_place` amends a place two times, drops it and has flume remove it, and asks `flume store --json`
- **THEN** the place's `amendments` holds the two objects in their order, each equal to the object that came in
