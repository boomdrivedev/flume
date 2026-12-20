# Spec Delta

## ADDED Requirements

### Requirement: The types read an earlier version's affinity choices as written

A held state that an earlier version wrote SHALL read and write back
unchanged where its place's stream is `from` `intent`, a start's
account is `from` `affinity`, or a move is `on` `intent`, with its
program or none. The seams SHALL hold these values to read them alone,
and no type SHALL carry an intent's affinity
(`an-upgrade-of-flume-or-sluice-starts-with-no-state`; 143, 147).

#### Scenario: A held state an earlier version wrote

- **WHEN** the JSON of a held state whose place's stream is `from` `intent`, whose start's account is `from` `affinity`, and whose moves hold one `on` `intent` for `agent` and one `on` `intent` with no program is read, and written again
- **THEN** it reads with each as written, and its JSON written again is the JSON read (143, 147)

### Requirement: The types of streams, pools, an account's choice and a start's record

The seams SHALL pass one type each for a stream, a pool, its strategy and its accounts, an account chosen and where from, a move between accounts, and a start's record of what its agent runs under, held as the start's `start_record` and holding digests and no value; each SHALL serialize to JSON and back unchanged (143 to 147, 153, 161).

#### Scenario: A held state with a stream, an account and a record

- **WHEN** a held state whose place has a stream with `from`, an intent, and a start with an account and a start's record is written and read
- **THEN** it reads back unchanged, and the record holds each variable's digest and no value (143 to 147, 161)

#### Scenario: A stage's move

- **WHEN** a held state whose moves hold code's move from agent-1 to agent-2, spent, is written and read
- **THEN** it reads back unchanged (146, 147)

## MODIFIED Requirements

### Requirement: The store keeps the host's own documents

The store seam SHALL read and write the host's own documents, each
account's spent time and reading in one document and each kept
branch's record, by its repository and branch, by key, compare-and-set
on a version as a place's held state is, and reached by every flume
process on the host. It SHALL keep no document of an intent (102 to
104, 153; `one-live-place-for-each-repository-kind-and-name`,
`affinity`).

#### Scenario: A host document written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

#### Scenario: A kept branch's record by its repository and branch

- **WHEN** the store seam's scenario `store: a kept branch's record is read and written by its repository and branch` writes a record of the branch `fix/one` of one repository and one of `fix/one` of a second repository, then writes nothing under the first
- **THEN** each record reads back as written under its own repository and branch, and after the third write the first reads none and the second reads as written (102, 103; `one-live-place-for-each-repository-kind-and-name`)

### Requirement: The types of a reading and a move past a threshold

The seams SHALL pass one type each for a reading, with when flume took
it, the agent and session it came from and its windows, for an
account's document of its spent time and its reading, for a pool's
threshold, the strategy `most-left`, and a move whose `why` is
`threshold` with its window and end; each SHALL serialize to JSON in
C.7's form and back unchanged, and a document or a move an earlier
release wrote SHALL read as written (147, 153, 184, 185, C.7;
core.14).

#### Scenario: A pool and a reading

- **WHEN** a most-left pool with a threshold of 85, and a reading taken from an agent's session of two windows, one 23.5% used with no reset, are written and read
- **THEN** each reads back unchanged, the strategy spelled `most-left`, the reading's `taken_at` RFC 3339's with its offset and the window's `used` 23.5, a share from 0 to 100 (184, 185, C.7)

#### Scenario: An account's document

- **WHEN** an account's document holding a spent time and a reading is written and read, and then one an earlier release wrote, holding `until`, `words` and `recorded_at` alone
- **THEN** the first reads back unchanged, and the second reads spent until its `until` with no reading (153, C.7)

#### Scenario: A move past a threshold

- **WHEN** a stage's move with `why` `threshold`, `window` `5-hour` and `until` 17:00 is written and read, and a move written before with neither
- **THEN** the first reads back unchanged and the second with no window and no end (147, 185)

### Requirement: The types of an account taken for its conversation and an agent left

The seams SHALL pass an account's choice from the conversation beside
the strategy, and a lost end's and a status agent's `left_in_pane`;
each SHALL serialize to JSON and back unchanged, and an end or a
status written before SHALL read with no agent left (43, 56, 77, 145).

#### Scenario: An account from the conversation and an agent left

- **WHEN** a held state whose talk start runs under work-2 chosen from its conversation, and whose earlier talk end gives `left_in_pane`, is written and read
- **THEN** it reads back unchanged (43, 145)

## REMOVED Requirements

### Requirement: An affinity written before reads with its one account

**Reason**: flume keeps no affinity, so no version reads an intent's document, one that an earlier version wrote among them (`affinity@e85d629a0f5b`).

**Migration**: None. The `intents/` folder that an earlier version wrote is read by nothing, and a host may remove it.

### Requirement: The types of streams, pools and a start's record

**Reason**: Its scenarios round-trip an intent's affinity, a type the seams no longer pass; the requirement "The types of streams, pools, an account's choice and a start's record" holds the rest of its behavior.

**Migration**: None.
