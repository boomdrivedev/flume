## ADDED Requirements

### Requirement: The agent seam names the tasks of its own work

The agent seam SHALL give each task of an agent's own work that runs, with its id, its description and since when it runs by the host's clock, written `{"id", "description", "since"}`, the last two left out while none. A profile that names no task SHALL give none, and the core SHALL ask for the tasks only where the profile builds own work and reads it running (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A task of own work

- **WHEN** the unit test `an_own_task_reads_back` writes and reads a task `b1` described `run the suite` since 1 000, and a task `b2` with neither
- **THEN** each reads back unchanged, the second written `{"id":"b2"}`

### Requirement: The types of an own-work report

The held state SHALL hold an end `of` `own_work`, with its stage, its start's number, `since`, when its agent was first read waiting on its own work, and `tasks`, each task its profile named. Its key SHALL be `own-work/<stage>/<start>`, a stage name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An own-work report

- **WHEN** the unit test `an_own_work_report_reads_back` writes and reads an own-work report of `code`'s start 2 and a held state holding it, and reads the keys `own-work/code/2` and `own-work/talk/east/3`
- **THEN** each reads back unchanged, the end keys as `own-work/code/2`, and the second key names the stage `talk/east` and start 3

#### Scenario: An own-work key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `own-work/construct`, `own-work//1` and `own-work/construct/one`
- **THEN** each is refused, naming the forms

### Requirement: A start holds since when its agent waits on its own work

A start's held record SHALL carry since when the settles have read its agent waiting, asking no one, with its own work running; none while they read it otherwise. It SHALL be left out of the JSON while none, and be none in a start written before (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent waits on its own work

- **WHEN** the unit test `a_start_on_its_own_work_reads_back` writes and reads a start whose agent a settle first read waiting on its own work at 100, and a start written before with no field for it
- **THEN** the first reads back with `own_work_since` 100, and the second reads none and is written again without the field
