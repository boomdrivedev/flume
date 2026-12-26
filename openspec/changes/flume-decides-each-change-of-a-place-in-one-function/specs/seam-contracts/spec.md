# Spec Delta

## ADDED Requirements

### Requirement: The core keeps the host's own records

The core SHALL read and write the host's own records by key: each account's spent time and reading as one record, each kept branch by its repository and branch, the host's watch, each drive's notes and each drive's live controls. A write SHALL name the version that it read, the count of the record's events, and SHALL be refused as moved where that version moved (102 to 104, 153; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A record written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

#### Scenario: A kept branch's record

- **WHEN** the unit test `a_kept_branch_reads_back_until_it_is_released` writes the record of a kept branch, reads it by its repository and branch, and releases it
- **THEN** it reads as written until its release, and then none

#### Scenario: The host's watch

- **WHEN** the unit test `a_watch_reads_back_and_its_settles_write_nothing` writes a watch, settles under it and reads it
- **THEN** the watch reads back, and its settles write nothing

### Requirement: The times of a recipient's notices stand in memory

`flume host` SHALL hold, by recipient and in memory alone, when its last notice was posted, how often it was posted again since one covered something new, and when its agent last ended a turn since. No store and no file SHALL hold them (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: The times

- **WHEN** the unit test `the_times_of_notices_stand_in_memory_alone` writes the times of a notice and reads them
- **THEN** they read as written, and the store of the host holds no new event

### Requirement: The types of a start that carries a conversation

The seams SHALL pass one type each for a stage's wait to carry a conversation, naming the start it carries and its cause, spent or lost; a start's conversation with that cause; a start carried that did not begin; the session in a start's record; and an unsettled start's other session. Each SHALL serialize to JSON and back unchanged (49, 146, 161, 179).

#### Scenario: A held state with a carried start

- **WHEN** a held state whose stage waits after a spent agent, whose start carries a conversation with its record's session, whose move says carried and which lists a start carried that did not begin is written and read
- **THEN** it reads back unchanged (146, 161, 179)

#### Scenario: A lost conversation's wait and conversation

- **WHEN** a held state whose talk waits to carry a lost start's conversation, and whose talk start 2 carries it, is written and read, and one whose wait and conversation name no cause is read
- **THEN** the first reads back unchanged with the cause lost, and the second reads with the cause spent (49, 179)

### Requirement: The types of an account's reading and of a move past a threshold

The seams SHALL pass one type each for a reading, with when flume took it, the agent and session it came from and its windows, for an account's record of its spent time and its reading, for a pool's threshold, the strategy `most-left`, and a move whose `why` is `threshold` with its window and end; each SHALL serialize to JSON in C.7's form and back unchanged (147, 153, 184, 185, C.7; core.14).

#### Scenario: A pool and a reading

- **WHEN** a most-left pool with a threshold of 85, and a reading taken from an agent's session of two windows, one 23.5% used with no reset, are written and read
- **THEN** each reads back unchanged, the strategy spelled `most-left`, the reading's `taken_at` RFC 3339's with its offset and the window's `used` 23.5, a share from 0 to 100 (184, 185, C.7)

#### Scenario: An account's record

- **WHEN** an account's record holding a spent time and a reading is written and read, and then one with a spent time alone
- **THEN** the first reads back unchanged, and the second reads spent with no reading (153, C.7)

#### Scenario: A move past a threshold

- **WHEN** a stage's move with `why` `threshold`, `window` `5-hour` and `until` 17:00 is written and read, and a move of another `why` with neither
- **THEN** the first reads back unchanged and the second with no window and no end (147, 185)

### Requirement: The types of an answer that a session took

The held state SHALL hold an end's `answer`, with its words, the act it came by, when it was taken and, where it was handed to a session, when it was sent and received; each start's count of the answers it took in its session; and an end's count of the answers its start took before it, each left out while there is none. An end's key SHALL count the answers only where there are some. (42, 43, 53, 75).

#### Scenario: Two answers

- **WHEN** held state with a start whose two ended-short ends each hold an answer, one by `retry` and one by `message`, is written and read back
- **THEN** it reads back equal, each field as written, and the two ends key apart (43, 75)

#### Scenario: An answer by tell

- **WHEN** held state whose end holds an answer by `tell` is read
- **THEN** the answer reads by `message`, and is written back as `message` (53)

### Requirement: An identity names the resume it is of

An agent's identity SHALL name, beside its repository, place, stage and start, the resume it is of that start, none for a start; it SHALL be written `flume:<repository>:<place>:<stage>:<start>` for a start and `flume:<repository>:<place>:<stage>:<start>.<resume>` for a resume, and one that names no resume SHALL read as a start's (30, 33, 213; core.10).

#### Scenario: A resume's identity round-trips

- **WHEN** the identity of the second resume of talk's first start is written, as JSON and as flume spells it, and read back
- **THEN** each equals the identity written, and its spelling ends `:talk:1.2` (33, 213)

#### Scenario: An identity with no resume

- **WHEN** an identity's JSON holds no resume
- **THEN** it reads as a start's (33, 74)

### Requirement: The types that surround a hibernation

The seams SHALL pass a conversation carried from a hibernated start, an agent kept open closed by its hibernation, the acts `hibernate` and `resume`, a start's mark that an answer is being handed to it, and the setting `hibernate_after`, each serialized to JSON and back unchanged (54, 56, 61, 198, 212, 213).

#### Scenario: Each round-trips

- **WHEN** a conversation whose cause is `hibernated`, a close by `hibernated`, the acts `hibernate` and `resume`, a start marked handing, and settings giving `hibernate_after` `20m` are each written to JSON and read back
- **THEN** each equals the value written (61)

### Requirement: The types of a place's checkouts

The seams SHALL pass a checkout to make as its repository, its folder and its revision; a move's outcome as moved, kept with its words, or gone; a standing role's place's held checkouts with its repository, its address, its folder, its base, its binding, its revision, where its base was read, when it was moved and its last move not made; and a resume by `delivery` (56, 193, 213, 214).

#### Scenario: Round-trip

- **WHEN** a held state with two checkouts, one with a move not made, and a start with a resume by `delivery`, is written and read again
- **THEN** each reads as written

### Requirement: A start says whether it began in another process

How a start began otherwise SHALL carry whether its program runs in another process than the one its start's launcher became: false by default, and left out of the JSON while false. Its words SHALL say so, naming no process's id (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: Begun in another process

- **WHEN** the unit test `a_start_begun_in_another_process_says_so` writes and reads a start begun in another process, and reads its words
- **THEN** it reads back unchanged, and its words say it began in another process than the one its start's launcher became

### Requirement: A start holds when its agent was read waiting

A start's held record SHALL carry when a settle first read its agent waiting and when one last did; none while none has, or once a settle read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start read waiting

- **WHEN** the unit test `a_start_read_waiting_reads_back` writes and reads a start whose agent a settle first read waiting at 100 and last at 160
- **THEN** it reads back unchanged with both times

### Requirement: A start holds since when its agent could not be read

A start's held record SHALL carry since when the settles have read its agent neither quiet nor working, asking or waiting on its own work, a part of it unread; none while they read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent was read unread

- **WHEN** the unit test `a_start_read_unread_reads_back` writes and reads a start whose agent a settle first read unread at 100
- **THEN** it reads back unchanged with that time

### Requirement: The type of an end that left nothing to do

The held state SHALL hold the end of a place with nothing left to do with its words and the commit at the branch's head that flume compared, keyed `over/nothing`. An end written with no commit SHALL read back with none. It SHALL serialize to JSON and back unchanged, its key SHALL be read back from its token alone, its recipients SHALL be each of the place's, and a notice SHALL carry it.

#### Scenario: The end round-trips

- **WHEN** held state that holds the end, for the recipients `east/planner` and `boomdrive`, is written and read back
- **THEN** it reads back equal, `over/nothing` reads back to its key, and the end is noticed and owed to both

### Requirement: The types of a place's earlier submissions

A place's held submission SHALL carry the earlier submissions whose ends are not known, each with its number, its id and whether flume's own submit replaced it, and a submission's end SHALL carry whether it is an earlier one's. (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Round trips

- **WHEN** the unit test `an_earlier_submission_round_trips` writes to JSON and reads back a held state with two earlier submissions and an earlier submission's end
- **THEN** each equals the value written

### Requirement: The types of the address of a place's agent

The seams SHALL give a place's agent's address, `place/<kind>--<name>/<token>`, read back to its short name and token and never read as a role's address, none where the place holds no token (`a-message-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: The address

- **WHEN** the unit test `a_places_address_is_never_a_roles` gives the address of a place `fix--one` whose token is `0a1b2c3d`, reads it back, and asks the same of `east/planner` and of a place with no token
- **THEN** it is `place/fix--one/0a1b2c3d`, read back to its two parts and not read as a role's; `east/planner` reads as no place's address, and the last gives none

### Requirement: A make that was cut off is said with its way out

The place seam SHALL say of a location whether what stands there was left by a make that was cut off, and then in words how a person clears it. It SHALL say nothing of anything else there, since a forced removal would throw away somebody's work. The refusal of a launch at that location, or over the branch that the make left, SHALL hold these words, and so SHALL status where the place that was being made still stands (`a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A worktree that git was adding

- **WHEN** the test `a_make_that_was_cut_off_says_how_to_clear_it` kills `git worktree add` as it writes the files, runs the commands that the words name, and asks the same of a worktree that a person locked and of one that a person repaired, on which git's lock stays
- **THEN** the two commands clear the worktree and its branch, the name can be made again, nothing is said of the others, and no command removes a branch that holds changes its base lacks

#### Scenario: The refusal of the next launch

- **WHEN** the test `a_make_that_a_stop_cut_off_is_no_made_place` launches a name whose make was cut off, with an id and with none, and one whose location holds somebody else's worktree
- **THEN** the refusal, or status where the place still stands since git keeps its locked worktree, says that a make was cut off there, and says it of nobody else's worktree

## MODIFIED Requirements

### Requirement: The types the seams pass

The seams SHALL pass one type for each of: a launch with its priority and its recipients (2, 3, 7, 8, 70, 130); a place and its held state, its priority and each stage's wait for room among it (62, 70, 73 to 76, 102 to 104); a kind with its stages as read-kinds returns them (18, 23); a deliverable in one of the six forms (24); and a prompt and its parts (27, 28). Each SHALL serialize to JSON and back unchanged.

#### Scenario: A type round-trips

- **WHEN** a value of each type is written to JSON and read back
- **THEN** it equals the value written

#### Scenario: A kind with two agents or two deliverables

- **WHEN** a kind's stage carries two agents or two deliverables as read-kinds returns them
- **THEN** the type keeps both, so the core can refuse the kind (4, 23)

### Requirement: The types of an agent, the terminal and a submission

The seams SHALL pass one type for each of: an agent's identity, its start's secret and a stop-short that needs an answer or found work (29, 30, 33, 41, 92); an agent's command with the program's folder-trust question, its answer and the program's kind (34, 88, C.4); the terminal's clues and what its tidy closed and kept (138, 139); and a submission with its outcomes, landed, failed, in conflict, held or withdrawn (99, 111 to 113, 117, 125, 133). Each SHALL serialize to JSON and back unchanged.

#### Scenario: An agent's command and a withdrawn submission round-trip

- **WHEN** an agent's command carrying its folder-trust question, its answer and its kind, and a submission withdrawn, are each written to JSON and read back
- **THEN** each equals the value written (34, 88, 125)

#### Scenario: A held submission and its outcome round-trip

- **WHEN** a submission held with the forge's words, a held outcome, a place's wait on a held landing and a held state whose submission's landing was refused are each written to JSON and read back
- **THEN** each equals the value written, and the held submission is not open (99, 112, 133)

### Requirement: The types of a mode

The seams SHALL pass one type each for flume's four modes, a mode as a layer gives it, one of the four or a table of programs, an agent's entry of it, a start's record of its mode, and a mode a start began in beside the mode asked; each SHALL serialize to JSON and back unchanged, and a bare word that is not one of the four SHALL be refused naming it (161, 162, 169).

#### Scenario: A held state with a mode

- **WHEN** a held state whose launch gives a table of programs, whose kind gives `edits`, and whose start records a mode and began in another is written and read
- **THEN** it reads back unchanged, and the same state written without any mode reads with none (161, 162)

#### Scenario: A bare word of a program's own

- **WHEN** a mode is read from the JSON word `"auto"`
- **THEN** it is refused naming `auto` and saying a program's own value goes under its program's name (169)

### Requirement: The types of a session, a label and the layers

The seams SHALL pass one type each for where an agent opens, a session and where it came from, `launch`, `stream-stage`, `stream-kind`, `stream`, `stream-name` or `own`, a stream's sessions for its kinds and stages, a label, where it came from and its share of its stream, and the configuration's values with their layers; each SHALL serialize to JSON and back unchanged, and a kind, a stream or settings that leave them out SHALL read with none (107, 143, 180, 181, 199, C.7).

#### Scenario: A held state with a session and a label

- **WHEN** a held state whose kind declares a label, whose launch's settings name a session, and whose live start holds its session and label, is written and read
- **THEN** it reads back unchanged (107, 180)

#### Scenario: A start's session from its stream's word for its stage

- **WHEN** a held state whose live start holds the session `work-review` from `stream-stage`, and a stream naming `work-design` for research and `work-review` for release's review, are written and read
- **THEN** each reads back unchanged, and a stream that names none reads with no session for any kind or stage (199)

### Requirement: The types of a view, a window and a stream's terminal

The seams SHALL pass one type each for a view's command, attach's answer, show's answer, a view, where a stream's multiplexer, view and terminal app came from, and a start's terminal; each SHALL serialize to JSON and back unchanged, a stream that names none reading with no multiplexer, view, terminal app or title, and a start that records none with no terminal (143, 187, 188, 190).

#### Scenario: A view, a window and a stream round-trip

- **WHEN** a command needing `XDG_CONFIG_HOME`, each of attach's and show's answers, each view, a stream's display from each of `stream`, `host` and `neither`, a stream with all four keys, and a start with its terminal are written to JSON and read back, and a stream and a start written with none of those keys are read
- **THEN** each equals the value written, the stream with none of the four keys reads so, and the start with no terminal (143, 187, 188, 190)

### Requirement: The types of own settings

The seams SHALL pass `programs`, a table of programs each giving a named file, with its path as written and as read, its keys and the keys left out of it, and `settings`, a table of JSON values, in an agent's settings; the layers `host-stream` and `host` beside the others; a profile's reserved keys; and a command's files. Each SHALL serialize to JSON and back unchanged, and settings that hold none SHALL read with none (32, 195, 196).

#### Scenario: A held state with own settings

- **WHEN** a held state whose launch gives `programs` for two programs, one with a named file whose `env` was left out, and whose start took a key from `host-stream`, is written and read
- **THEN** it reads back unchanged, holding `env` by name alone, and the same state written with no `programs` reads with none (195)

### Requirement: The seams carry a repository's settings for every kind

The kinds read SHALL carry a repository's settings for every kind apart from its settings for each kind, and a place SHALL keep them as the launch read them; each SHALL serialize to JSON and back unchanged, and a read with none SHALL read with none (21, 32, 195, C.2).

#### Scenario: A held state with a repository's settings for every kind

- **WHEN** a kinds read and a held state whose repository gave `attribution` for every kind are written and read
- **THEN** each reads back unchanged, and the same written with none reads with none (195)

### Requirement: The types of an account taken for its conversation and an agent left

The seams SHALL pass an account's choice from the conversation beside the strategy, and a lost end's and a status agent's `left_in_pane`; each SHALL serialize to JSON and back unchanged, and an end or a status that names none SHALL read with no agent left (43, 56, 77, 145).

#### Scenario: An account from the conversation and an agent left

- **WHEN** a held state whose talk start runs under work-2 chosen from its conversation, and whose earlier talk end gives `left_in_pane`, is written and read
- **THEN** it reads back unchanged (43, 145)

### Requirement: The types of a live session

The seams SHALL pass one type for live's answer and one for a process it names; a stage's wait SHALL hold the processes or what could not be read as last read, and a place kept SHALL hold the processes that keep it. Each SHALL serialize to JSON and back unchanged (49, 64, 207).

#### Scenario: A wait on a live session

- **WHEN** a held state whose talk waits on process 4242, and a place kept while its session runs, are written and read
- **THEN** each reads back unchanged (49, 64, 207)

### Requirement: The types of a standing agent

The seams SHALL pass one type each for a standing agent's entry, a part's named agents, and an address's standing as status gives it with what was found, and `SessionFrom` SHALL take `role`; each SHALL serialize to JSON and back unchanged (56, 132; core.14).

#### Scenario: A standing address round-trips

- **WHEN** a standing entry, a part's agents, and an address's standing found one, none, several and unread, with a session from `role`, are written and read
- **THEN** each reads back unchanged, and an address that holds no standing reads with none (core.14)

### Requirement: The settings carry an effort

`Settings` SHALL carry an optional effort, taken whole by `Settings::under` as the model is, serialized to JSON and back unchanged, and settings that name none SHALL read with none (32, 197).

#### Scenario: A held state with an effort

- **WHEN** a held state whose launch gives verify the effort `max` and whose kind gives every stage `high` is written and read
- **THEN** it reads back unchanged, and the same state written without any effort reads with none (32, 197)

### Requirement: The types of an agent kept open

The held state SHALL hold a stage end's `open_until` and `closed`, with when, why, one of `time`, `stopped`, `agent_ended` and `account_spent`, when its agent was ended and whether a bare agent was left in its pane, and a setting's `keep_open` as written, each left out while there is none (56, 75, 77, 198).

#### Scenario: An agent let go

- **WHEN** held state with an agent let go by `account_spent` and ended is written and read back
- **THEN** it reads back equal, each field as written (75)

### Requirement: The types of a base place and the watch

`flume-seams` SHALL hold `SubmitHead`, `BranchOpened`, `BranchClosed`, `BranchRemoved::Refused`, `HostKey::Watch`, `Watched` and the line `Clues` carries, each written and read back by its round trip (61, 139, 202 to 206 and 208).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written (61)

### Requirement: The host gives what its sources declare of roles

The host SHALL give, as its sources stand at each call and keeping nothing between calls, each address one entry declares with that entry, a run's, a standing agent's or a carried one's; each entry that declares nothing for its address, with its source and why; and each source whose roles file cannot be read, with the file and why (132, 191, 193, C.7).

#### Scenario: What a source declares round-trips

- **WHEN** a run's entry with every key and with none it may leave out, a standing agent's, a carried address's, an entry refused and a roles file not read are written and read
- **THEN** each reads back unchanged, and a run that names no source reads with none (core.14)

### Requirement: A stop-short's end holds the answer being taken

A stop-short's end SHALL hold the answer being taken for it, while one is: who gives it and the key it named, when it was claimed and until when it holds; the host and the command of flume's that took it; the answer's words and act; whether they are handed to the agent kept open; and when they were last sent there. An end with no claim SHALL read as claimed by none (42, 75).

#### Scenario: A claim read back

- **WHEN** held state whose stop-short's end is claimed by an answer of `east/ops` naming its key, taken on `deneb` by the command `4242@100.000000` with its words, handed and sent, is written and read back, and an end with no claim is read
- **THEN** it reads back equal, the claim's `by`, `key`, `at`, `until`, `host`, `process`, `words`, `act`, `handed` and `sent` as written, and the other end reads claimed by none (42, 75)

### Requirement: The types of a forecast and a base place's fixes

`flume-seams` SHALL hold `Forecast`, the kind's fix kind and its bound on `Kind`, `FixKind` and `FixOf` on `PlaceRecord`, `ForecastHeld` and `BaseFix` with `FixCause` and `FixEnded` on `HeldState`, and `RecipientsFrom::BasePlace`, each written and read back by its round trip, and left out while there is none (21, 61, 203, 210).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written (61)

### Requirement: The types of a hibernation

The seams SHALL pass a kind's stage saying whether it hibernates; a stage state `hibernating`; a start's hibernation, since when and why; and each resume of a start, when, by what, its identity and its conversation. Each SHALL serialize to JSON and back unchanged, each left out while there is none (56, 61, 74, 212, 213).

#### Scenario: A hibernated start round-trips

- **WHEN** a held state whose talk start hibernated idle, was resumed once by a message and carried its conversation, is written to JSON and read back
- **THEN** it equals the value written, and its JSON gives the stage's state `hibernating`, the hibernation's `why` `idle` and the resume's `by` `message` (61)

### Requirement: The type of a recipient a standing agent's launch gave

`flume-seams` SHALL hold `RecipientsFrom::Standing`, with the standing agent's name, `agent`, and the source that declares it, `source`, serialized with `from` `standing`, written and read back by its round trip beside the variants before it (7, 61, 132; core.14).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state whose recipients came from the standing agent `east-planner`, declared by `acme`, and reads it back, beside each variant before it
- **THEN** each reads as written, the standing one's JSON giving `from` `standing`, `agent` `east-planner` and `source` `acme` (61)

### Requirement: The types of a statechart kind and its place

The seams SHALL pass a kind's statechart, each stage parameter of it, a session held as a stage of its place, and a statechart place's held engine state, answers and stage entries as types that round-trip through JSON, each field left out while empty (21, 103, 177).

#### Scenario: Round trips

- **WHEN** a statechart kind, a held session and a statechart place's held state are written and read back, and a kind and a held state that hold none are read
- **THEN** each reads back equal, and the last two read with no statechart, no session and no engine state (21, 177)

### Requirement: The types of a take

`flume-seams` SHALL hold `TakeHeld` on `HeldState`, `FixCause`'s take causes and `EndOf::Take`, each written and read back by its round trip (61, 203, 212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state with an open take, one with a landed take, a fix caused by a take's conflict and one by a take's failure, and an end of a take, and reads each back
- **THEN** each reads as written (61)

### Requirement: The types of a command stage

The seams SHALL pass a command stage's command and its program, a launch's and a place's parameters, a start marked a command's, a run's exit and output, the stage state `failed` and the wait for a failed command stage as types that round-trip through JSON, each field left out while empty (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: Round trips

- **WHEN** the unit test `a_held_state_with_a_command_stage` writes a statechart kind with a command stage, a place with parameters, a command's start, a failed run's end and a place waiting on a failed command stage, and reads each back
- **THEN** each reads back equal

### Requirement: The settings carry a model and an effort per program

`Settings` SHALL carry its model and its effort each as one value or a table of programs, each taken whole by `Settings::under`, the agent's entry its program's. Each SHALL serialize to JSON as the string or the object it was written as, and read back unchanged. A table that names no program SHALL be refused where it is read (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: A held state with a model's table and an effort's

- **WHEN** the unit test `a_held_state_with_a_models_table_and_an_efforts` writes and reads a held state whose launch gives the model `{ agent = "large", other = "small" }` and the effort `{ agent = "high" }`, and whose kind gives the model `medium`
- **THEN** it reads back unchanged, the entry for `agent` is `large` and for `nonesuch` none, and a state written with the model `"medium"` alone reads it as one value

#### Scenario: A table that names no program

- **WHEN** the same test reads a model from the JSON object `{}`
- **THEN** it is refused, saying the table names no program

### Requirement: An agent's command carries the launcher's words

An agent's command SHALL carry the words that run its program through flume's launcher: the launcher's program and its arguments, after which a terminal puts the program and its arguments. It SHALL carry none by default, and left out of the JSON while none (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A command with the launcher's words and one without

- **WHEN** the unit test `a_command_carries_the_launchers_words` writes and reads a command naming the launcher `/opt/flume/bin/flume` with `ack launched --`, and one naming none
- **THEN** each reads back unchanged, and the second's JSON holds no launcher

### Requirement: An agent's command carries its hold's words

An agent's command, and a run's, SHALL carry its hold's words, which a terminal puts before the launcher's words and the program. It SHALL carry none by default, and left out of the JSON while none (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A command with its hold's words and one without

- **WHEN** the unit test `a_command_carries_its_holds_words` writes and reads a command whose hold's words are `/usr/bin/systemd-run --user --scope --` beside the launcher's words, and one with none
- **THEN** each reads back unchanged, and the second's JSON holds no hold

### Requirement: A place records its starts' holds

A place's held state SHALL record each start's hold: the start's identity, its secret, the scope its hold made, why the host made none where its hold says why, and when the host answered its end ended. None SHALL be written while there is none (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: Round trips of a place's holds

- **WHEN** the unit test `a_places_holds_round_trip` writes and reads a place holding one hold with a scope that is ended and one with no scope, with why the host made none, that is not
- **THEN** each reads back unchanged, and the hold with a scope writes no why

### Requirement: A start holds since when its agent waits on its own work

A start's held record SHALL carry since when the settles have read its agent waiting, asking no one, with its own work running; none while they read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent waits on its own work

- **WHEN** the unit test `a_start_on_its_own_work_reads_back` writes and reads a start whose agent a settle first read waiting on its own work at 100, and a start with none
- **THEN** the first reads back with `own_work_since` 100, and the second reads none and is written without the field

### Requirement: The types of a conflict's entries and a base place's wait on them

`flume-seams` SHALL hold the entry a conflict names, the entries on a conflict's state, outcome and forecast, the base place's wait on its contested entries on `HeldState`, each fix's revision of the base on `BaseFix`, each written and read back by its round trip. (61, 203, 212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs`'s test `a_conflicts_entries_round_trip` writes a conflict's state and outcome naming two entries and a forecast naming one, and its test `a_base_places_wait_on_its_entries_round_trips` a held state waiting on an entry and a fix holding its revision, each reading them back
- **THEN** each reads as written (61)

### Requirement: The types of an exit and an observation

The seams SHALL pass one type for an agent's exit, its code, ended with no code read, gone when its watch was armed, lapsed, never opened, or never renewed; one for what a watch heard; and one for an observation, coming up, living with its doing and what it said, unknown with why, or exited with its exit. Each SHALL serialize to JSON and back unchanged.

#### Scenario: Round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads each exit, each answer of a watch, and each observation, a living one working with its start's word, its receipt and its asking read
- **THEN** each reads back unchanged

### Requirement: The held start keeps its unanswered open

A held start whose open went unanswered SHALL hold `unanswered`, the terminal's words of it, left out while there is none (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A start with an unanswered open

- **WHEN** the unit test `a_start_whose_open_went_unanswered_round_trips` writes and reads a start with `unanswered` and one without
- **THEN** each reads back unchanged, and the second holds no `unanswered` in its JSON

### Requirement: A submission's record gives the hold it waits on

The merge queue seam SHALL give, with each submission that it reads, the hold on its target that keeps it waiting: the check, the file, and since when by the host's clock. It SHALL give none where no hold keeps it. The field SHALL be left out of the JSON while none, and SHALL read as none where it is absent (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: With a hold and without

- **WHEN** the unit test `a_submissions_branch_hold_round_trips` writes and reads a submission with a hold and one with none
- **THEN** both read back unchanged, the second written with no `branch_hold`

### Requirement: The drive store names a place's launch and end events by their generated names

The drive store seam SHALL take the names of the events that its read of launches and ends gives, a place's launch of each version and its end, from their generated types, and a test SHALL hold them to the definition with flume-events' check, so a new version of a launch or an end fails that test until the seam reads it or passes it over (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The launch and end events held to the definition

- **WHEN** the unit test `the_launch_and_end_events_are_held_to_the_definition` checks the seam's launch and end events as read, with `v9.PlaceLaunched` and `v9.PlaceEnded` passed over
- **THEN** they are `v1.PlaceLaunched`, `v3.PlaceLaunched`, `v10.PlaceLaunched`, `v1.PlaceEnded` and `v10.PlaceEnded`, and the check names nothing

### Requirement: The drive store gives its launch and end events after a number

The drive store seam SHALL give the `PlaceLaunched` and `PlaceEnded` events that the store's settled order holds after a number, every writer's, each with its number in that order, the numbers rising, or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL ask flume host for it (`a-reader-keeps-its-own-position`, `each-command-of-flume-asks-flume-host`).

#### Scenario: The drive store's launch and end events over the fake and the profile

- **WHEN** the drive store scenario `launch_and_end_events_after_a_number` commits a place's launch, a run's start, a `v4.Delivery`, the place's end and a second place's launch, and reads the launch and end events after 0, then after the end's number
- **THEN** the first read gives the two launches and the end in the order they were committed, with rising numbers, and no run and no delivery; the second gives the second place's launch alone

#### Scenario: Through flume host's socket

- **WHEN** the unit test `a_launches_ask_gives_the_stores_launch_and_end_events` has a place's launch and its end in the store of `local`, and asks `launches` of flume host's socket naming `local` after 0, then after the launch's number
- **THEN** the first answer gives the launch and the end with the numbers the store gave them, as the open store gives them, and the second gives the end alone

## REMOVED Requirements

### Requirement: The store keeps the host's own documents

**Reason**: They are events of the store of the host.

**Migration**: The requirement "The core keeps the host's own records".

### Requirement: The store holds the host's watch

**Reason**: It is an event of the store of the host.

**Migration**: The requirement "The core keeps the host's own records".

### Requirement: The store gives a host document's version alone

**Reason**: They are events of the store of the host.

**Migration**: The requirement "The core keeps the host's own records".

### Requirement: The store holds the times of a recipient's notices

**Reason**: flume host holds them in memory alone.

**Migration**: The requirement "The times of a recipient's notices stand in memory".

### Requirement: The types read an earlier version's affinity choices as written

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: None: no type carries an affinity.

### Requirement: The types of a carried start

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of a start that carries a conversation".

### Requirement: The types of a reading and a move past a threshold

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of an account's reading and of a move past a threshold".

### Requirement: The types of an answer taken in a session

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of an answer that a session took".

### Requirement: An identity names its resume

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "An identity names the resume it is of".

### Requirement: The types around a hibernation

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types that surround a hibernation".

### Requirement: The types of a checkout

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of a place's checkouts".

### Requirement: A start begun in another process says so

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A start says whether it began in another process".

### Requirement: A start holds when settles read its agent waiting

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A start holds when its agent was read waiting".

### Requirement: A start holds since when its agent was read unread

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A start holds since when its agent could not be read".

### Requirement: The type of an end with nothing left to do

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The type of an end that left nothing to do".

### Requirement: The types of an earlier submission

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of a place's earlier submissions".

### Requirement: The types of a place's address and a message's state

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The types of the address of a place's agent".
