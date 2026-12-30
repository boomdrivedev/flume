# Spec Delta

## ADDED Requirements

### Requirement: A note counts under what the notes keep of its place

A note on a version that an older store names by an origin SHALL count under the kept id that makes that origin. Where the notes keep the origin of a place that an earlier flume launched, a note on a version of an id SHALL count under it where the place's launch, in the drive's store, gives that id.

#### Scenario: A note on a version of an older store

- **WHEN** ada's send in entry 3712 holds a note on a version of the origin that the id of `study--cache` makes
- **THEN** one place is launched, which keeps that id, and its brief names the origin

#### Scenario: A note on a place that an earlier flume launched

- **WHEN** `study--cache` keeps an origin in place of an id, and ada's send holds a note on a version of the place's own id
- **THEN** one place is launched, for the origin that the drive's notes keep

### Requirement: A send reaches a place that stands as a message

Where a live place of the origin stands on the host and was not closed, the notes of a send SHALL be one message at the address of its agent, recorded once, and SHALL launch nothing. The message SHALL give the person and each note with its claim, version, paragraph, words and selected words, and ask for versions that answer each note.

#### Scenario: A note on an open elaboration

- **WHEN** the scenario `sent notes: a send reaches an open elaboration` has ada send, in entry 3712, two notes on versions of `elb-1`, whose talk conclude hibernates on this host, and two settles run
- **THEN** conclude's own session resumes with one message that gives both notes, and no place is launched

#### Scenario: A place of no elaboration

- **WHEN** the same scenario sends a note on what a live place of no elaboration proposed
- **THEN** its agent gets the message, and no place is launched

### Requirement: A send opens a closed elaboration again

A send whose entry in the claim store's log is above that of an elaboration's close SHALL launch its kind in a new place that names the same elaboration and keeps the same origin. Its launch id SHALL be the published `launch_id` of the elaboration and the send's entry, so that one send gives one launch. Any other send SHALL launch nothing, which flume's log SHALL say once. No time SHALL decide it.

#### Scenario: A note after the close

- **WHEN** the scenario `sent notes: a send opens a closed elaboration again` closes `elb-1` at entry 3700, and ada then sends a note on its version in entry 3712
- **THEN** one place is launched for `elb-1` under the launch id of entry 3712, and its claims carry `elb-1`

#### Scenario: A note from before the close

- **WHEN** the same scenario reads, after that close, a send of ada's in entry 3698, whose time is after the close's
- **THEN** nothing is launched, and the log says it once

### Requirement: One computer acts on a send

Of an elaboration, a host SHALL act on a send only where a live place of it stands there, or where the host made the elaboration's newest place in the drive's store. Where a newer launch of the elaboration is offered and its place does not stand yet, the notes SHALL stay owed and reach that place on this host. Where it is open on another host, this one SHALL do nothing with them.

#### Scenario: Two hosts that ran it

- **WHEN** the scenario `sent notes: one computer acts on a send` has two hosts keep `elb-1`, whose newest place the second one made, and both read ada's send
- **THEN** the second alone launches

#### Scenario: Opened again by a yes

- **WHEN** a yes opened `elb-1` again and its launch is offered, ada's send is read before its place stands, and the place is then launched here
- **THEN** the send launches nothing, and the place's agent gets the notes as one message

### Requirement: The brief of a place that opens an elaboration again holds what was said

The brief of a place launched for a send SHALL also hold the words that the earlier place was launched with, and each question that a place of the same origin asked with its answer, as the drive's store holds them (`an-elaboration-stays-open-until-it-is-closed`).

#### Scenario: A question and its answer

- **WHEN** the scenario `sent notes: the brief holds what was said` opens `elb-1` again, whose earlier place was launched with "how do we cache" and had one question answered
- **THEN** the brief holds those words, the question and its answer, after the notes and before what was proposed

## MODIFIED Requirements

### Requirement: Each send launches one place for each origin flume keeps

flume SHALL group each send's notes by the origin of the version each is on, and owe one launch for each origin its drive's notes keep and no live place of the host has. A note whose version names neither, or one of no kept place, SHALL launch nothing. One write SHALL record the read's last entry as the position, with each owed launch, before any launch is made.

#### Scenario: Notes on two origins and on none

- **WHEN** `study--cache` and `study--wire` were tidied, and ada's send in entry 3712 holds two notes on the origin of the first, one on the origin of the second, one on an origin which the notes do not keep, and one on a version of no origin, and the read gives 3720 as the last entry
- **THEN** one place is launched for `study--cache` with its two notes, one for `study--wire` with its note, nothing for the others, and the position is 3720

#### Scenario: A note on a version of a correlation id

- **WHEN** ada's send in entry 3712 holds a note on a version of the id of `study--cache`, and one on a version of an id that no kept place has
- **THEN** one place is launched, for `study--cache` with its one note, and it names what the drive's notes keep

#### Scenario: A send flume launches nothing for

- **WHEN** a send holds notes only on origins the drive's notes do not keep
- **THEN** nothing is launched, and the position moves to the read's last entry

#### Scenario: Two sends

- **WHEN** one read gives ada's sends in entries 3712 and 3800, each noting the origin of `study--cache`, which was tidied
- **THEN** one place is launched for the first send, and its agent gets the notes of the second as a message

### Requirement: The new place is launched as the earlier place's

The new place SHALL run the earlier place's kind, by its source and name, at its base's current revision, or the declaration that place's launch carried. It SHALL be in the same repository and drive, on the same base, at the same priority, with the same recipients and intent, and with no settings, holds or mark. Its launch SHALL name no stream: the host's order gives it. It SHALL keep the earlier place, its elaboration and origin as its own, the send's entry and the stem.

#### Scenario: The place launched for a send

- **WHEN** ada's send in entry 3712 notes a version of the origin of `study--cache`, which was tidied and ran in `east` by its launch and is kept with `main`, priority 3 and the recipient `ops`, the host's selector of `match = { kind = "study" }` gives `stream = "talks"`, and the repository's `study` is now at version 2
- **THEN** a place of `study@2` is launched in `acme` on `main` in `talks`, from `host-kind`, and not in `east`, at priority 3 with the recipient `ops` and no holds, and status gives it the earlier place `study--cache`, its origin and entry 3712 (143, 203)

#### Scenario: A kind its launch carried

- **WHEN** the earlier place ran a kind its launch carried as a declaration
- **THEN** the new place's launch carries the same declaration

#### Scenario: The new place proposes under its own origin

- **WHEN** the new place's kind proposes, and the earlier place kept the origin `elb-1`, or its own id where no elaboration started it
- **THEN** its stage's prompt names that same origin, and the drive's notes keep it once, with the new place

### Requirement: The new place's brief carries the notes and what the earlier place proposed

The brief SHALL be one line that asks for new versions answering each note, named by the same id, or by the same origin where the store takes no id; then each note with its claim, version, paragraph, words, its selected words between the words before and after them, and its person; then the earlier place and its origin, with each version of the claim store's last round on that origin and the act that closed it, or each version that waits.

#### Scenario: The brief of two notes

- **WHEN** ada's send in entry 3712 holds a note on paragraph 2 of `a@1` and a note on the words "a drive" of paragraph 3 of `b@1`, and the fake claim store answers the origin of `study--cache` ended accepted by ada, closing `a@1` and `b@1`
- **THEN** the brief's first line asks for versions answering each note, then gives the note on `a@1` paragraph 2 with its words and ada, the note on `b@1` paragraph 3 with "a drive", then `study--cache` with its origin, and `a@1` and `b@1` accepted by ada

### Requirement: A launch that names an origin records it on the host

A launch that names a claims origin SHALL keep it in its drive's notes, events of the store of the host, with what launching the kind again needs: the claims profile, the repository's folder, the place, its kind and any declaration its launch carried, its name, base, priority, recipients and intent, and no stream. The entry SHALL stay after the place is tidied. A later launch that names the same origin SHALL replace it.

#### Scenario: An origin kept after the tidy

- **WHEN** `study--cache` is launched in `acme` on `main` in the stream `east` at priority 3 with the recipient `ops`, for the elaboration `elb-1`, and the place is later dropped and tidied
- **THEN** the drive's notes hold `elb-1` with the claims profile, the repository's folder, the place, `study`, `cache`, `main`, 3 and `ops`, and no stream

#### Scenario: A later place of the same origin

- **WHEN** a second `study--cache` is launched after the first was tidied, on the base `trial`, for the same elaboration
- **THEN** the drive's notes hold the origin once, with the second place and `trial`

#### Scenario: A kind that delivers no claims

- **WHEN** a kind none of whose stages delivers claims is launched
- **THEN** the drive's notes keep its origin, since its agent can propose
