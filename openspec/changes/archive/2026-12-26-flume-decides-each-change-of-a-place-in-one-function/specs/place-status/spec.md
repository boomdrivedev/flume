# Spec Delta

## ADDED Requirements

### Requirement: Status gives what each stage that waits to start waits on

Status SHALL give each stage of a place that waits to start its `waits`, the one reason that holds it, with since when: on its caller, where its kind has it wait; on its place's readiness, with the step that failed; or on the host, with the want that its entry in the host's queue gives, the same as that entry. No other stage SHALL give one. The person's form SHALL give it under the stage as `waits:` and its reason (56, 70, 130).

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

### Requirement: Status gives a place's stream and intent, and each agent's account and moves

Status SHALL give a place's stream and intent, each with where it came from, its current agent's account with whether its conversation or the strategy chose it, each stage's move between accounts with from, to, why, when and that the cache was lost, and each start that began without its settings, naming its variables alone (56, 143, 145 to 147, 161).

#### Scenario: A stage that moved

- **WHEN** status is asked of a place whose code stage moved from work-1 to work-2 when work-1 was spent
- **THEN** the agent's account reads work-2 from the strategy, and the place's moves give code, work-1, work-2, spent, when, and the cache lost, in the JSON and the person's form (56, 146)

#### Scenario: Two programs of one place

- **WHEN** status is asked of a place whose code started on agent-2 from the strategy while agent-1 was spent, and whose review started on other-1 from the strategy
- **THEN** the place's moves are empty, the review's agent reads other-1 from the strategy, and its line says from the strategy (56, 147, S80)

#### Scenario: A start without its settings

- **WHEN** status is asked of a place whose code start began without `CLAUDE_CONFIG_DIR`
- **THEN** it names the start and `CLAUDE_CONFIG_DIR` as missing, and no value (56, 161)

### Requirement: Status says that a stage moved off an account past its threshold

A move of a stage off an account past its threshold SHALL give `why` `threshold`, with the window that held the account and when that window resets; a move of another `why` SHALL give neither (56, 147, 185; core.14).

#### Scenario: A stage's move past a threshold

- **WHEN** a place's code ran on work-1, work-1 is then past its threshold in `5-hour` until 17:00, and code starts again on work-2
- **THEN** the place's moves give code's move from work-1 to work-2 with `why` `threshold`, `window` `5-hour` and `until` 17:00, and the person's form says work-1 was past its threshold in `5-hour` until 17:00 (56, 147, 185)

### Requirement: Status gives a place's priority and where it came from

Status SHALL give a place's priority with where it came from: `launch` for its launch's, zero where it gave none; `offer` for an offer's; `origin` for a fix's base place's or the earlier place's of a place for notes; `role` for a role's entry's; `caller` for a caller's change; or `control`, with the live control's id. The person's form SHALL give the source beside a priority it names (56, 70).

#### Scenario: Each source of a priority

- **WHEN** the engine scenario `a_priority_from_each_source` launches a fix at priority 5, changes a second fix's priority to 7 by a caller, reprioritises a third to 9 by a live control, and has a base place at priority 3 launch its fix
- **THEN** status gives the first 5 from `launch`, the second 7 from `caller`, the third 9 from `control` with the control's id, and the base place's fix 3 from `origin` (56, 70, 180)

#### Scenario: An offer's priority and a role's

- **WHEN** the engine scenarios `an_offers_priority_from_the_offer` and `a_roles_run_priority_from_its_entry` take an offer at priority 4, and wake a role whose entry gives priority 6
- **THEN** status gives the offer's place 4 from `offer`, and the role's run 6 from `role` (56, 70)

#### Scenario: A priority's source in the person's form

- **WHEN** the unit test `a_priority_with_its_source` forms a place at priority 7 from `caller`, one at 9 from `control` with the id `c-1`, and one at zero from `launch`
- **THEN** the first's facts give `priority 7 (from a caller's change)`, the second's `priority 9 (from the live control c-1)`, and the third's no priority (56)

### Requirement: Status gives a place's kind with its source

Status SHALL give a place's kind's `identity` and `kind_from`: its source, and for a host's source the source's file and the kind's directory, for the repository's the declaration's file and the base's revision, for a launch's the declaration's file, and for a package its hash and the lock that recorded it; `declared` SHALL take `host` for a host's source, each as the launch read it (19, 21, 56).

#### Scenario: A kind of a host's source

- **WHEN** status is asked of a place of acme/review@1, locked in the host's lock
- **THEN** it gives the identity `acme/review@1`, `declared` `host`, and `kind_from` with the source `acme`, the source's file, the kind's directory, its hash and the host's lock's file, and the person's form gives them on the kind's line (19, 56)

#### Scenario: The repository's, a launch's and flume's own

- **WHEN** status is asked of places of the repository's bump@2, a launch's `--kinds` kind and flume's own change@2
- **THEN** the first gives `repo/bump@2` with `.config/flume.toml` and the base's revision, the second `launch/<name>@<version>` with the file's path, and the third `flume/change@2` with its hash and no lock (19, 56)

### Requirement: Status gives each pool and where it came from

Status SHALL give the pool of a place's current agent, and of each stream of the host, with where it came from: `stream` for the stream's own `pool`, or `host` for the host's. A start whose pool has no source SHALL give none. The person's form SHALL name the agent's pool as the stream's or the host's (56, 144).

#### Scenario: The stream's pool and the host's

- **WHEN** the engine scenario `each_pool_with_its_source` has `[streams.work] pool = "work"` and `[host] pool = "personal"`, and fixes start in `work` and in `default`
- **THEN** the agent in `work` gives its account's pool `work` from `stream`, the agent in `default` gives `personal` from `host`, and the host's `streams` give `work` its pool from `stream` and `default` its pool from `host` (56, 144)

#### Scenario: A pool with no source

- **WHEN** the round trip `a_start_whose_pool_has_no_source` reads a held state whose start's account names its pool with no source
- **THEN** it reads the pool with no source, and writes it again leaving the source out (56)

#### Scenario: The pool's source in the person's form

- **WHEN** the unit test `an_agents_pool_with_its_source` forms an agent on work-2 of `work` from `stream` by the strategy, one on personal-1 of `personal` from `host`, and one on work-3 of `work` with no source
- **THEN** their lines give `on the account work-2 of the stream's pool work (from the strategy)`, `on the account personal-1 of the host's pool personal (from the strategy)` and `on the account work-3 of work (from the strategy)` (56, 144)

### Requirement: Status gives each place's id and drive in flume's store

Status SHALL give each place's id in flume's store as `store_id`: its trace's id, so a reader joins a place of status to the same place of the store. Status SHALL give each place's `drive`, the drive whose store holds it, `local` for a place whose launch named no attached drive (`a-place-is-named-in-flumes-store-by-its-trace`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A launched place's id

- **WHEN** status is asked of a place launched over the fakes
- **THEN** its `store_id` is its trace's id, its `drive` is `local`, and the fake drive store of `local` holds the place under the same id

#### Scenario: A place of an attached drive

- **WHEN** status is asked of a place launched over the fakes naming a drive that the fake host's attachments name
- **THEN** its `drive` is that drive, and the fake store of that drive holds the place under its `store_id`

## MODIFIED Requirements

### Requirement: Status says what a waiting place waits on

Status SHALL give a stop-short's words and whether it needs an answer or found work, or a failed submission's words, or a held submission's with the forge's words as the merge queue's record gives them, and, for a place waiting on its caller, the move it waits on and since when, and, for an answer, whether its agent is kept open for it and until when, or when and why it was let go and whether it is ended (56, 112, 130, 198).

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

Status SHALL give each place's recipients, each with where it came from, a recipient a standing agent's launch gave with that agent and the source that declares it; the role a stop-short named; each end's key, and a stop-short's answer with who gave it and when (56, 130, 132, 193).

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

Status SHALL give, beside clause 56's other facts, each place's recipients and its ends; for a place waiting on its caller, the move, since when and whether it is stalled; for a place whose stop-short's answer is being taken, the take, its stop-short's key, in place of the move; a role run's address; each stage's made lines; and the ends owed to an address the host names no role for (43, 56, 75, 129, 130, 132).

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds each address's standing with its agent, stream, session and its `from`, terminal and what was found, and the wake's held answer, and an answer lacking one fails the suite (61; core.14)

#### Scenario: An answer being taken

- **WHEN** the suite's field list is read
- **THEN** it holds a place's `answer_take`, its `stop_short` and each field of its `take`, and an answer lacking one fails the suite (61, 75)

### Requirement: Status words a stop-short's role by what it says

Where a stop-short named a role, status's person's form, the inbox and a session's words SHALL give a stop-short that found work as handed to that role, and one that needs an answer as asking it; a stop-short that says neither SHALL read as needing an answer. The JSON form SHALL give the role as the stop-short's `addressee` beside its `needs`, whichever it says (a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles).

#### Scenario: A stage that found work for a role

- **WHEN** a construct stopped short having found work for `west/ops`, saying "The plan misreads the queue."
- **THEN** its stage's line gives `handed to west/ops, saying: The plan misreads the queue.`, and no `asking`

#### Scenario: A stage that needs an answer from a role

- **WHEN** a construct stopped short needing an answer from `west/ops`, saying "Which queue is deployed?"
- **THEN** its stage's line gives `asking west/ops, saying: Which queue is deployed?`

#### Scenario: A place waiting on found work in the inbox and a stall

- **WHEN** a place waits on its caller on a construct's stop-short that found work for `east/ops`, and a stall of it reached `east/planner`
- **THEN** the inbox gives its stop-short as `found work, handed to east/ops`, the stall's end line as `its stop-short found work, handed to east/ops`, and a session's words as `found work, handed to east/ops:`, none of them `asking`

### Requirement: One status takes one reading of the places

One status SHALL read every place of this host once for the whole answer, whatever the count of base places, and SHALL keep that reading for no other ask (status-reads-each-fact-where-it-lives-and-changes-nothing).

#### Scenario: Several base places in one status

- **WHEN** status is asked of three base places together, one with a fix on its branch, then of that one alone, then of it again once another fix was launched on its branch, then of a landed place kept for its pending end
- **THEN** each ask reads every place once, and the third gives both fixes on the branch (56, 58, 203)

### Requirement: Status gives every end expired on the host

Status SHALL give, for the host, each end expired for a recipient, of every place, tidied ones among them, with its place, its key, its delivery's key and drive, the recipient, whether its name is known and when it expired, reading each store's delivery events once for the ask, and the person's form SHALL print each (43, 56; weir 104, 106; core.15).

#### Scenario: Two expired ends

- **WHEN** two tidied fixes' landings are pending for `bomdrive` past the host's span, and status is asked of the host
- **THEN** the JSON form's `expired` gives both, each naming `bomdrive`, `known` false, its place, its delivery's key and its drive, and the person's form prints a line for each saying `never confirmed`

### Requirement: Status gives each message left at a place that ended

Status of the host SHALL give, as `undelivered`, each message unconfirmed at the address of a place that ended, with the address, its key, first line, sender and time, whether it is expired, whether its sender was told and the command that confirms it, read from the log once the host let go of the place (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `flumes-store-keeps-each-place-after-its-document-goes`).

#### Scenario: A fix that landed unread

- **WHEN** the engine scenario `place status: status gives a message left at a place that ended` lands a fix with `ops`'s message unconfirmed, its other ends confirmed, and asks status of the host
- **THEN** the fix is gone from the host, `undelivered` gives the message at the fix's address, `ops` told, and once the command it gives runs `undelivered` gives none

### Requirement: Status gives where a place's base was read

Status SHALL give, for each place, where its launch read the base's
revision: `merge-queue`, `origin`, `no-origin` or `origin-lacks`, as
`base_from` in the JSON form and beside the base in the person's form
(56, C.1).

#### Scenario: Where the base was read

- **WHEN** status is asked of a place cut at origin's base, and of one cut at the host's own where origin holds none
- **THEN** the JSON form gives `base_from` `origin` and `origin-lacks`, and the person's form `from main (at origin)` and `from trial (the host's own, origin holding none)` (56, C.1)

## REMOVED Requirements

### Requirement: Status gives why each stage that waits to start waits

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "Status gives what each stage that waits to start waits on".

### Requirement: Status gives a place's stream, intent, account and moves

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status gives a place's stream and intent, and each agent's account and moves".

### Requirement: Status says a move off an account past its threshold

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status says that a stage moved off an account past its threshold".

### Requirement: Status gives a place's priority with its source

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status gives a place's priority and where it came from".

### Requirement: Status gives where a place's kind came from

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status gives a place's kind with its source".

### Requirement: Status gives each pool with its source

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status gives each pool and where it came from".

### Requirement: Status gives each place's id in flume's store

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Status gives each place's id and drive in flume's store".
