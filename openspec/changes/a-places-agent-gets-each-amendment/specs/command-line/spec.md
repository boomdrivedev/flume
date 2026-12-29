# Spec Delta

## ADDED Requirements

### Requirement: flume amend takes a whole amendment from a file

`flume amend <place> --amendment <file> --json` SHALL ask flume host to keep the `unit_amendment` that the file holds, or standard input for `-`, whole and unchanged, `made_by` and `follows` included. It SHALL print the published answer alone: `{"answer":"kept","queued":<bool>}` with exit 0, or `{"answer":"refused","reason":"landed"}` or `"ended"` with exit 1. The same id again SHALL get the same answer. The argument SHALL stand with none of a person's own words, claims or id.

#### Scenario: Kept, and asked again

- **WHEN** the end-to-end test `amend_keeps_a_whole_amendment_and_answers_in_the_published_form` amends a running place two times with one file whose `made_by` and `follows` name ids
- **THEN** both print `{"answer":"kept","queued":false}` and exit 0, and `flume status <place> --json` gives in `amendments` the file's object once, equal to it

#### Scenario: Work that ended

- **WHEN** the same test amends a place that was dropped and is still held
- **THEN** it prints `{"answer":"refused","reason":"ended"}` and exits 1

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

Where flume refuses an amendment for a reason other than `landed` and `ended`, `flume amend --json` SHALL print flume's own `refused` answer, with its reason, and exit 1. It SHALL never print such a refusal as `landed`, `ended` or kept.

#### Scenario: A place with no unit

- **WHEN** the end-to-end test `a_refusal_with_no_published_reason_is_flumes_own_answer` amends a base place, and then a place that flume does not hold
- **THEN** each prints an object whose one key is `refused` with the reason, and exits 1
