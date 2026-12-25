# Spec Delta

## ADDED Requirements

### Requirement: Status gives what each stage that waits to start waits on

Status SHALL give each stage of a place that waits to start its
`waits`, the one reason that holds it, with since when: on its
caller, where its kind has it wait; on its place's readiness, with the step that failed;
or on the host, with the want that its entry in the host's queue gives,
the same as that entry. No other stage SHALL give one. The person's
form SHALL give it under the stage as `waits:` and its reason (56, 70,
130).

#### Scenario: A stage that its kind has wait

- **WHEN** the engine scenario `a_stage_its_kind_has_wait_waits_on_its_caller` reaches a code stage that its kind has wait for its caller
- **THEN** status gives code's `waits` on `caller`, with since when, and gives no other stage a `waits` (56, 130)

#### Scenario: A failed readiness

- **WHEN** the engine scenario `a_failed_readiness_waits_on_its_step` launches a change whose readiness step `toolchain` fails with the words `no devenv`
- **THEN** status gives its first stage's `waits` on `readiness`, with `toolchain: no devenv` and since when the stage waited (56, 130)

#### Scenario: A stage waiting for room

- **WHEN** the engine scenario `a_waiting_stage_gives_its_queues_want` has the host bounded at one with one agent running, and a second fix's code stage comes to wait
- **THEN** status gives that code stage's `waits` on `host`, its want the host's room at its bound of one, equal to the want of its entry in the host's queue, and since the time its entry gives (56, 70)

#### Scenario: A stage's reason in the person's form

- **WHEN** the unit test `a_stages_waits_in_the_persons_form` forms a place whose code stage its kind has wait for its caller, and another whose code stage waits its turn with two stages ahead of it
- **THEN** each stage's lines give `waits:` with its reason, `its caller's retry, as its kind says` and `its turn, 2 stages ahead of it can start` (56)

## MODIFIED Requirements

### Requirement: Status says what a waiting place waits on

Status SHALL give a stop-short's words and whether it needs an answer or
found work, or a failed submission's words, or a held submission's with
the forge's words as the merge queue's record gives them, and, for a
place waiting on its caller, the move it waits on and since when, and, for an answer, whether its agent is kept
open for it and until when, or when and why it was let go and whether it
is ended (56, 112, 130, 198).

#### Scenario: A place waiting on an answer

- **WHEN** status is asked of a place whose construct ended short needing an answer at a time t, its agent kept open
- **THEN** it gives the move waited on as a retry of construct, since t, the question whole, and its agent kept open until t plus its `keep_open`, in the JSON form and the person's (56, 130)

#### Scenario: Its agent let go

- **WHEN** status is asked of that place once its agent was let go by its time and ended
- **THEN** it gives the same move since t, and its agent let go with when, `time`, and when it was ended (130, 198, S104)

#### Scenario: A submission whose landing the forge refused

- **WHEN** status is asked of a fix whose submission a settle at a time t read held, the fake merge queue's record holding the forge's words
- **THEN** it gives the submission held with the record's words, and the move waited on as a retry of code for `forge_refused`, since t, with the words the wait was written with, in the JSON form and the person's (56, 99, 112, 130)

### Requirement: Status gives who answers a place

Status SHALL give each place's recipients, each with where it came
from, a recipient a standing agent's launch gave with that agent and
the source that declares it; the role a stop-short named; each end's
key, and a stop-short's answer with who gave it and when (56, 130, 132, 193).

#### Scenario: Recipients and their sources

- **WHEN** one place names `ops` at its launch and another took its stream's answerer `east/operator`
- **THEN** status gives the first `ops` from the launch and the second `east/operator` from the stream's answerer, declared by the source `acme`, in the JSON form and the person's

#### Scenario: A recipient from a standing agent's launch

- **WHEN** a place was launched naming no recipient from the pane of `east-planner`, which `acme` gives `east/planner`
- **THEN** status gives `east/planner` from the standing agent `east-planner`, declared by `acme`: in the JSON form `recipients_from` with `from` `standing`, `agent` and `source`, and in the person's as `east/planner, from the standing agent east-planner that launched it, declared by acme` (56, 132)

#### Scenario: An answered question

- **WHEN** a construct's stop-short in `east`, naming `ops`, was answered by a retry naming its key from the run of `east/ops`
- **THEN** status gives the end's key, `east/ops` as its addressee, and the answer's words with `east/ops` and when

### Requirement: Status gives a place's recipients, what waits, what was made and the ends owed to no role

Status SHALL give, beside clause 56's other facts, each place's
recipients and its ends; for a place waiting on its caller, the move,
since when and whether it is stalled; for a place whose
stop-short's answer is being taken, the take, its stop-short's key, in
place of the move; a role run's address; each stage's made lines; and
the ends owed to an address the host names no role for (43, 56, 75,
129, 130, 132).

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds each address's standing with its agent, stream, session and its `from`, terminal and what was found, and the wake's held answer, and an answer lacking one fails the suite (61; core.14)

#### Scenario: An answer being taken

- **WHEN** the suite's field list is read
- **THEN** it holds a place's `answer_take`, its `stop_short` and each field of its `take`, and an answer lacking one fails the suite (61, 75)

## REMOVED Requirements

### Requirement: Status gives why each stage that waits to start waits

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "Status gives what each stage that waits to start waits on".
