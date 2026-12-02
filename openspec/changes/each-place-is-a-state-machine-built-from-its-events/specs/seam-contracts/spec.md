## MODIFIED Requirements

### Requirement: The store keeps the host's own documents

The store seam SHALL read and write the host's own documents, each
account's spent time and reading in one document and each intent's
affinity, by key, compare-and-set on a version, and reached by every
flume process on the host (102 to 104, 153).

#### Scenario: A host document written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

### Requirement: The drive store's operations

The drive store seam (`each-tool-keeps-its-own-store-for-each-drive`) SHALL give its store's id, `<store>_<drive>`; SHALL commit a list of events in order, all or none, or say why not; SHALL give one place's state, and each place's state that is not removed in order of its id; and SHALL give one place's events in the order committed, or why it cannot be read. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `LaunchAsked`, the make begun and the place made
- **THEN** the place's state gives the place live, and its events are those three in that order

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, the place's state and its events hold neither event

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place's state as its events give it: the facts its launch asked, its phase, its stages and their starts, its submission, its holds and waits, its questions with their answers, its ends, its side effects begun and ended, and a statechart place's engine state (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit a place's removal
- **THEN** the seam gives the place's state no more, and still gives its events

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit a second `LaunchAsked` for a place that one already launched
- **THEN** the seam gives the place once, as its first request made it

#### Scenario: A side effect open

- **WHEN** the drive store scenarios commit `EffectBegun` for a place's make and no outcome
- **THEN** the place's state gives the make open, and once its outcome is committed, gives it ended

### Requirement: The types of an agent, the terminal and a submission

The seams SHALL pass one type for each of: an agent's identity, its
start's secret and a stop-short that needs an answer or found work (29,
30, 33, 41, 92); an agent's command with the program's folder-trust
question, its answer and the program's kind (34, 88, C.4); the
terminal's clues and what its tidy closed and kept (138, 139); and a
submission with its outcomes, landed, failed, in conflict, held or
withdrawn (99, 111 to 113, 117, 125, 133). Each SHALL serialize to JSON
and back unchanged.

#### Scenario: An agent's command and a withdrawn submission round-trip

- **WHEN** an agent's command carrying its folder-trust question, its answer and its kind, and a submission withdrawn, are each written to JSON and read back
- **THEN** each equals the value written (34, 88, 125)

#### Scenario: A held submission and its outcome round-trip

- **WHEN** a submission held with the forge's words, a held outcome, a place's wait on a held landing and a held state whose submission's landing was refused are each written to JSON and read back
- **THEN** each equals the value written, and the held submission is not open (99, 112, 133)

### Requirement: The types of a mode

The seams SHALL pass one type each for flume's four modes, a mode as a
layer gives it, one of the four or a table of programs, an agent's
entry of it, a start's record of its mode, and a mode a start began in
beside the mode asked; each SHALL serialize to JSON and back unchanged,
and a bare
word that is not one of the four SHALL be refused naming it (161, 162,
169).

#### Scenario: A held state with a mode

- **WHEN** a held state whose launch gives a table of programs, whose kind gives `edits`, and whose start records a mode and began in another is written and read
- **THEN** it reads back unchanged (161, 162)

#### Scenario: A bare word of a program's own

- **WHEN** a mode is read from the JSON word `"auto"`
- **THEN** it is refused naming `auto` and saying a program's own value goes under its program's name (169)

### Requirement: The types of a session, a label and the layers

The seams SHALL pass one type each for where an agent opens, a session
and where it came from, `launch`, `stream-stage`, `stream-kind`,
`stream`, `stream-name` or `own`, a stream's sessions for its kinds and
stages, a label, where it came from and its share of its stream, and
the configuration's values with their layers; each SHALL serialize to
JSON and back unchanged, and a kind, a stream or settings
written before them SHALL read with none (107, 143, 180, 181, 199, C.7).

#### Scenario: A held state with a session and a label

- **WHEN** a held state whose kind declares a label, whose launch's settings name a session, and whose live start holds its session and label, is written and read
- **THEN** it reads back unchanged (107, 180)

#### Scenario: A start's session from its stream's word for its stage

- **WHEN** a held state whose live start holds the session `work-review` from `stream-stage`, and a stream naming `work-design` for research and `work-review` for release's review, are written and read
- **THEN** each reads back unchanged, and a stream written before reads with no session for any kind or stage (199)

### Requirement: The types of a view, a window and a stream's terminal

The seams SHALL pass one type each for a view's command, attach's
answer, show's answer, a view, where a stream's multiplexer, view and
terminal app came from, and a start's terminal; each SHALL serialize to
JSON and back unchanged, a stream written before reading with no
multiplexer, view, terminal app or title (143, 187, 188, 190).

#### Scenario: A view, a window and a stream round-trip

- **WHEN** a command needing `XDG_CONFIG_HOME`, each of attach's and show's answers, each view, a stream's display from each of `stream`, `host` and `neither`, a stream with all four keys, and a start with its terminal are written to JSON and read back, and a stream written with none of those keys is read
- **THEN** each equals the value written, and the stream written before reads with none of its four keys (143, 187, 188, 190)

### Requirement: The types of own settings

The seams SHALL pass `programs`, a table of programs each giving a
named file, with its path as written and as read, its keys and the keys
left out of it, and `settings`, a table of JSON values, in an agent's
settings; the layers `host-stream` and `host` beside the others; a
profile's reserved keys; and a command's files.
Each SHALL serialize to JSON and back unchanged (32, 195, 196).

#### Scenario: A held state with own settings

- **WHEN** a held state whose launch gives `programs` for two programs, one with a named file whose `env` was left out, and whose start took a key from `host-stream`, is written and read
- **THEN** it reads back unchanged, holding `env` by name alone (195)

### Requirement: The seams carry a repository's settings for every kind

The kinds read SHALL carry a repository's settings for every kind
apart from its settings for each kind, and a place's held state SHALL
keep them as the launch read them; each SHALL serialize to JSON and
back unchanged, and a kinds read written before them SHALL read with
none (21, 32, 195, C.2).

#### Scenario: A held state with a repository's settings for every kind

- **WHEN** a kinds read and a held state whose repository gave `attribution` for every kind are written and read
- **THEN** each reads back unchanged, and the kinds read written with none reads with none (195)

### Requirement: The types of an account taken for its conversation and an agent left

The seams SHALL pass an account's choice from the conversation beside
the affinity and the strategy, and a lost end's and a status agent's
`left_in_pane`; each SHALL serialize to JSON and back unchanged, and a
status written before SHALL read with no agent left (43, 56, 77, 145).

#### Scenario: An account from the conversation and an agent left

- **WHEN** a held state whose talk start runs under work-2 chosen from its conversation, and whose earlier talk end gives `left_in_pane`, is written and read
- **THEN** it reads back unchanged (43, 145)

### Requirement: The settings carry an effort

`Settings` SHALL carry an optional effort, taken whole by
`Settings::under` as the model is, serialized to JSON and back
unchanged (32, 197).

#### Scenario: A held state with an effort

- **WHEN** a held state whose launch gives verify the effort `max` and whose kind gives every stage `high` is written and read
- **THEN** it reads back unchanged (32, 197)

### Requirement: The types of an agent kept open

The held state SHALL hold a stage end's `open_until` and `closed`, with
when, why, one of `time`, `stopped`, `agent_ended` and `account_spent`,
when its agent was ended and whether a bare agent was left in its pane,
and a setting's `keep_open` as written (56, 75, 77, 198).

#### Scenario: An agent let go

- **WHEN** held state with an agent let go by `account_spent` and ended is written and read back
- **THEN** it reads back equal, each field as written (75)

### Requirement: The types of a base place and the watch

`flume-seams` SHALL hold `SubmitHead`, `BranchOpened`, `BranchClosed`,
`BranchRemoved::Refused`, `HostKey::Watch`, `Watched` and the line
`Clues` carries, each written and read back by its round trip, a
host's state written before reading as it did (61, 139, 202 to 206 and
208).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written, and a host's state written before this change reads unchanged (61)

### Requirement: A stop-short's end holds the answer being taken

A stop-short's end SHALL hold the answer being taken for it, while one
is: who gives it and the key it named, as its command names them, when
it was claimed and until when the claim holds, past which a later
answer may take the stop-short (42, 75).

#### Scenario: A claim read back

- **WHEN** held state whose stop-short's end is claimed by an answer of `east/ops` naming its key is written and read back
- **THEN** it reads back equal, the claim's `by`, `key`, `at` and `until` as written (42, 75)

### Requirement: The types of a forecast and a base place's fixes

`flume-seams` SHALL hold `Forecast`, the kind's fix kind and its bound
on `Kind`, `FixKind` and `FixOf` on `PlaceRecord`, `ForecastHeld` and
`BaseFix` with `FixCause` and `FixEnded` on `HeldState`, and
`RecipientsFrom::BasePlace`, each written and read back by its round
trip, a kind written before reading as naming no fix kind (21, 61, 203,
210).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written (61)

### Requirement: The agent seam's deliver part

The agent seam SHALL say whether the program takes words as one prompt
the next time its agent waits by its own channel, leaving its input as
a person left it, not offered where its profile says nothing; and a
start's held state SHALL hold the messages waiting for that start's
take, each with its words, when, who sent it and when it was taken
(54, 214, 215).

#### Scenario: The fake agent's deliver

- **WHEN** the fake agent is set to offer deliver, and held state with a start holding one message taken and one waiting is written and read back
- **THEN** `deliver` answers offered, and the state reads back equal (75, 215)

#### Scenario: A profile that names no deliver

- **WHEN** `deliver` is asked of an agent profile that says nothing of it, as the common profile will not
- **THEN** it answers not offered (171, 215)

### Requirement: The types of a hibernation

The seams SHALL pass a kind's stage saying whether it hibernates; a
stage state `hibernating`; a start's hibernation, since when and why;
and each resume of a start, when, by what, its identity and its
conversation. Each SHALL serialize to JSON and back unchanged (56, 61, 212,
213).

#### Scenario: A hibernated start round-trips

- **WHEN** a held state whose talk start hibernated idle, was resumed once by a message and carried its conversation, is written to JSON and read back
- **THEN** it equals the value written, and its JSON gives the stage's state `hibernating`, the hibernation's `why` `idle` and the resume's `by` `message` (61)

### Requirement: The type of a recipient a standing agent's launch gave

`flume-seams` SHALL hold `RecipientsFrom::Standing`, with the standing
agent's name, `agent`, and the source that declares it, `source`,
serialized with `from` `standing`, written and read back by its round
trip beside the variants before it (7, 61, 132; core.14).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state whose recipients came from the standing agent `east-planner`, declared by `acme`, and reads it back, beside each variant before it
- **THEN** each reads as written, the standing one's JSON giving `from` `standing`, `agent` `east-planner` and `source` `acme` (61)

### Requirement: The types of a statechart kind and its place

The seams SHALL pass a kind's statechart, each stage parameter of it, a
session held as a stage of its place, and a statechart place's held
engine state, answers and stage entries as types that round-trip
through JSON, each new field left out while empty, so that a kind written before
reads unchanged (21, 103, 177).

#### Scenario: Round trips

- **WHEN** a statechart kind, a held session and a statechart place's held state are written and read back, and a kind written before this change is read
- **THEN** each reads back equal, and the earlier kind reads with no statechart (21, 177)

## ADDED Requirements

### Requirement: A carried start's types round-trip

The seams SHALL pass one type each for a stage's wait to carry a
conversation, naming the start it carries and its cause, spent or
lost; a start's conversation with that cause; a start carried that did
not begin; the session in a start's record; and an unsettled start's
other session. Each SHALL serialize to JSON and back unchanged (49, 146, 161, 179).

#### Scenario: A held state with a carried start

- **WHEN** a held state whose stage waits after a spent agent, whose start carries a conversation with its record's session, whose move says carried and which lists a start carried that did not begin is written and read
- **THEN** it reads back unchanged (146, 161, 179)

#### Scenario: A lost conversation's wait and conversation

- **WHEN** a held state whose talk waits to carry a lost start's conversation, and whose talk start 2 carries it, is written and read
- **THEN** it reads back unchanged with the cause lost (49, 179)

### Requirement: An answer taken in a session round-trips

The held state SHALL hold an end's `answer`, with its words, the act it
came by, when it was taken and, where it was handed to a session, when
it was sent and received; each start's count of the answers it took in
its session; and an end's count of the answers its start took before
it. An end's key SHALL count the answers only where there are some. An
answer's act written `tell` before SHALL read as `message` (42, 43, 53,
75).

#### Scenario: Two answers

- **WHEN** held state with a start whose two ended-short ends each hold an answer, one by `retry` and one by `message`, is written and read back
- **THEN** it reads back equal, each field as written, and the two ends key apart (43, 75)

#### Scenario: An answer by tell

- **WHEN** held state whose end holds an answer by `tell` is read
- **THEN** the answer reads by `message`, and is written back as `message` (53)

### Requirement: The host's deliveries and a place's token round-trip

`flume-seams` SHALL hold `HostKey::Deliveries` and
`HostDocument::Deliveries`, its records each a `DeliveryRecord` written
and read through `weir-delivery`'s JSON; `PlaceRecord::token`;
and `DeliveredBy::SessionStart`; each written and read back by its round
trip (43, 61, C.7; weir C.8; core.4).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a deliveries document holding one record of each of weir's four formats, a place's record with a token, and a delivery by `session_start`, and reads each back
- **THEN** each reads as written, the document's records spelled as weir's `json::write` spells them

#### Scenario: A record weir refuses

- **WHEN** a deliveries document holding a `weir-delivery/1` record with no reader is read
- **THEN** it is refused naming the field `readers`, in weir's words (weir 100)

### Requirement: The types around a hibernation round-trip

The seams SHALL pass a conversation carried from a hibernated start, an
agent kept open closed by its hibernation, the acts `hibernate` and
`resume`, a start's mark that a message is being handed to it, and the
setting `hibernate_after`, each serialized to JSON and back unchanged
(54, 56, 61, 198, 212, 213).

#### Scenario: Each round-trips

- **WHEN** a conversation whose cause is `hibernated`, a close by `hibernated`, the acts `hibernate` and `resume`, a start marked handing, and settings giving `hibernate_after` `20m` are each written to JSON and read back
- **THEN** each equals the value written (61)

### Requirement: A checkout's types round-trip

The seams SHALL pass a checkout to make as its repository, its folder
and its revision; a move's outcome as moved, kept with its words, or
gone; a standing role's place's held checkouts with its repository, its
address, its folder, its base, its binding, its revision, where its base
was read, when it was moved and its last move not made; and a resume by
`delivery` (56, 193, 213, 214).

#### Scenario: Round-trip

- **WHEN** a held state with two checkouts, one with a move not made, and a start with a resume by `delivery`, is written and read again
- **THEN** each reads as written

### Requirement: The store seam keeps no place's state

The store seam SHALL give each place's own folder, what its stages wrote there and its materials, and the host's own documents. It SHALL read and write no document of a place's state (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: The store's operations

- **WHEN** the store seam's scenarios run against the fake store
- **THEN** each operation they exercise is of a place's folder, its materials or a host document, and none reads or writes a place's state

### Requirement: The store keeps a place's materials

The store seam SHALL write a place's material whole and give its SHA-256, and SHALL give a material's bytes by the place and the digest, or none where it has none. A material written again SHALL change nothing (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: A material written twice

- **WHEN** the store seam's scenarios write one material of a place twice and read it by its digest
- **THEN** both writes give the same digest, the read gives the bytes, and a digest never written reads as none

## REMOVED Requirements

### Requirement: A notice's claim says whether its send is unanswered

**Reason**: No end holds a notice's claim: a notice is claimed in the host's deliveries, and version 1 of flume's store holds no `noticing`.

**Migration**: None: no document of a place is read, and no event holds a claim.

### Requirement: The types of a carried start

**Reason**: No document of a place is read, so no held state written before is read; the round trip of its types is the requirement "A carried start's types round-trip".

**Migration**: None.

### Requirement: The types of an answer taken in a session

**Reason**: No document of a place is read, so no held state written before is read; the round trip of its types is the requirement "An answer taken in a session round-trips".

**Migration**: None.

### Requirement: The types of the host's deliveries and a place's token

**Reason**: No document of a place is read, so no held state written before is read; the round trip of its types is the requirement "The host's deliveries and a place's token round-trip".

**Migration**: None.

### Requirement: The types around a hibernation

**Reason**: No document of a place is read, so no held state written before is read; the round trip of its types is the requirement "The types around a hibernation round-trip".

**Migration**: None.

### Requirement: The types of a checkout

**Reason**: No document of a place is read, so no held state written before is read; the round trip of its types is the requirement "A checkout's types round-trip".

**Migration**: None.
