## ADDED Requirements

### Requirement: Status gives why each stage that waits to start waits

Status SHALL give each stage of a place that waits to start its
`waits`, the one reason that holds it, with since when: on hold, with
the hold's words; on its place's readiness, with the step that failed;
or on the host, with the want that its entry in the host's queue gives,
the same as that entry. No other stage SHALL give one. The person's
form SHALL give it under the stage as `waits:` and its reason (56, 70,
130).

#### Scenario: A stage held at the launch

- **WHEN** the engine scenario `a_held_stage_waits_on_its_hold` launches a fix with `--hold code` and the hold's words `read the plan first`, and its code stage is reached
- **THEN** status gives code's `waits` on `hold`, with those words and since when code was held, and gives no other stage a `waits` (56, 130)

#### Scenario: A failed readiness

- **WHEN** the engine scenario `a_failed_readiness_waits_on_its_step` launches a change whose readiness step `toolchain` fails with the words `no devenv`
- **THEN** status gives its first stage's `waits` on `readiness`, with `toolchain: no devenv` and since when the stage waited (56, 130)

#### Scenario: A stage waiting for room

- **WHEN** the engine scenario `a_waiting_stage_gives_its_queues_want` has the host bounded at one with one agent running, and a second fix's code stage comes to wait
- **THEN** status gives that code stage's `waits` on `host`, its want the host's room at its bound of one, equal to the want of its entry in the host's queue, and since the time its entry gives (56, 70)

#### Scenario: A stage's reason in the person's form

- **WHEN** the unit test `a_stages_waits_in_the_persons_form` forms a place whose code stage waits on a hold with words, and another whose code stage waits its turn with two stages ahead of it
- **THEN** each stage's lines give `waits:` with its reason, `a hold, on its caller's word: <words>` and `its turn, 2 stages ahead of it can start` (56)

### Requirement: Status gives a place's input

Status SHALL give a place's brief whole, as its launch kept it, and the
file that holds its launch's parameters, each none where the launch
gave none. The person's form SHALL give the brief's first line and the
parameters' file (56).

#### Scenario: A brief and parameters

- **WHEN** the engine scenario `status_gives_the_input` launches a fix with a brief of two lines and parameters, and a second fix with neither
- **THEN** status gives the first fix's `brief` whole, both lines, and its `params` as the file in the place's own folder, and gives the second fix neither (56)

#### Scenario: The input in the person's form

- **WHEN** the unit test `a_places_input_lines` forms a place whose brief has two lines and whose parameters lie in a file
- **THEN** the place's lines give `brief:` with the brief's first line, and `parameters:` with the file (56)

### Requirement: Status gives a place's priority with its source

Status SHALL give a place's priority with where it came from: `launch`
for its launch's, zero where it gave none; `offer` for an offer's;
`origin` for a fix's base place's or the earlier place's of a place for
notes; `role` for a role's entry's; `caller` for a caller's change; or
`control`, with the live control's id. A document written before SHALL
read as from `launch`. The person's form SHALL give the source beside a
priority it names (56, 70).

#### Scenario: Each source of a priority

- **WHEN** the engine scenario `a_priority_from_each_source` launches a fix at priority 5, changes a second fix's priority to 7 by a caller, reprioritises a third to 9 by a live control, and has a base place at priority 3 launch its fix
- **THEN** status gives the first 5 from `launch`, the second 7 from `caller`, the third 9 from `control` with the control's id, and the base place's fix 3 from `origin` (56, 70, 180)

#### Scenario: An offer's priority and a role's

- **WHEN** the engine scenarios `an_offers_priority_from_the_offer` and `a_roles_run_priority_from_its_entry` take an offer at priority 4, and wake a role whose entry gives priority 6
- **THEN** status gives the offer's place 4 from `offer`, and the role's run 6 from `role` (56, 70)

#### Scenario: A priority's source in the person's form

- **WHEN** the unit test `a_priority_with_its_source` forms a place at priority 7 from `caller`, one at 9 from `control` with the id `c-1`, and one at zero from `launch`
- **THEN** the first's facts give `priority 7 (from a caller's change)`, the second's `priority 9 (from the live control c-1)`, and the third's no priority (56)

#### Scenario: A document written before

- **WHEN** the round trip `a_held_state_with_no_priority_source` reads a held state that holds a priority and no source
- **THEN** it reads the priority with its source `launch`, and writes it again with that source (56)

### Requirement: Status gives each pool with its source

Status SHALL give the pool of a place's current agent, and of each
stream of the host, with where it came from: `stream` for the stream's
own `pool`, or `host` for the host's. A start recorded before SHALL give
its pool with no source. The person's form SHALL name the agent's pool
as the stream's or the host's (56, 144).

#### Scenario: The stream's pool and the host's

- **WHEN** the engine scenario `each_pool_with_its_source` has `[streams.work] pool = "work"` and `[host] pool = "personal"`, and fixes start in `work` and in `default`
- **THEN** the agent in `work` gives its account's pool `work` from `stream`, the agent in `default` gives `personal` from `host`, and the host's `streams` give `work` its pool from `stream` and `default` its pool from `host` (56, 144)

#### Scenario: A start recorded before

- **WHEN** the round trip `a_start_whose_pool_has_no_source` reads a held state whose start's account names its pool with no source
- **THEN** it reads the pool with no source, and writes it again leaving the source out (56)

#### Scenario: The pool's source in the person's form

- **WHEN** the unit test `an_agents_pool_with_its_source` forms an agent on work-2 of `work` from `stream` by the strategy, one on personal-1 of `personal` from `host`, and one on work-3 of `work` with no source
- **THEN** their lines give `on the account work-2 of the stream's pool work (from the strategy)`, `on the account personal-1 of the host's pool personal (from the strategy)` and `on the account work-3 of work (from the strategy)` (56, 144)
