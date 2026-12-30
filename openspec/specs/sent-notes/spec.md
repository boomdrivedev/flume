# sent-notes Specification

## Purpose
How flume launches a kind again for the notes the person sent on what a place of that kind proposed: the origins it keeps on the host, its read of the sends at each watch, the place it launches for each noted origin, and its brief (`flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`). In an elaboration, the notes go to the agent of its open place as one message, and a send after its close opens it again in a new place.

## Requirements

### Requirement: The watch keeps the origins of the places held before

Before it reads the sends, each watch's settle SHALL keep in its drive's notes the origin of each held place that names one and has no entry there, as a launch keeps it.

#### Scenario: A place launched before

- **WHEN** a held place `study--cache` names the origin `elaboration:acme/study--cache`, its drive's notes hold no entry for it, and a caller keeping watch settles twice
- **THEN** after the first settle the drive's notes hold the origin with that place, and the second settle writes no entry

### Requirement: The watch reads the sends of each drive that keeps an origin

Each watch's settle SHALL read the sends after flume's position once on each drive the host serves whose notes keep an origin, through each claims profile those origins name, waiting for nothing. A drive whose notes keep no origin, or that the host no longer serves, SHALL reach no claim store. With no position kept, the read SHALL begin after entry 0.

#### Scenario: One read at each watch

- **WHEN** the drive `local`'s notes keep `elaboration:acme/study--cache` through the fake claim store, and a caller keeping watch settles twice
- **THEN** the fake claim store records two reads of the sends on `local`, the first after 0

#### Scenario: A drive that keeps no origin

- **WHEN** the host serves `local` and `drv-a`, and only `local`'s notes keep an origin
- **THEN** a watch's settle reads the sends on `local` alone

#### Scenario: A drive the host no longer serves

- **WHEN** `drv-b`'s notes keep an origin, and no attachment and no held place of the host names `drv-b` any more
- **THEN** a watch's settle reads nothing on `drv-b`

### Requirement: A read of the sends that could not run changes nothing

A read of the sends that could not run SHALL leave the drive's position and owed launches as they were, keep its words until a read runs, and hold back no other drive's read.

#### Scenario: One drive cannot be read

- **WHEN** the fake claim store cannot read the sends of `drv-a` with the words "the store cannot be opened", and gives a send on `local` that notes a version of a kept origin
- **THEN** `drv-a`'s position is unchanged and status gives those words for it, and `local`'s send launches its place at the same settle

### Requirement: Each send launches one place for each origin flume keeps

flume SHALL group each send's notes by the origin of the version each is on, and owe one launch for each origin its drive's notes keep. A note on a version that carries a correlation id in place of an origin SHALL count under the kept origin of the place whose launch, in the drive's store, gives that id. A note whose version names neither, or one of no kept place, SHALL launch nothing. One write SHALL record the read's last entry as the position, with each owed launch, before any launch is made.

#### Scenario: Notes on two origins and on none

- **WHEN** ada's send in entry 3712 holds two notes on `elaboration:acme/study--cache`, one on `elaboration:acme/study--wire`, one on `elaboration:beta/plan--x`, which the notes do not keep, and one on a version of no origin, and the read gives 3720 as the last entry
- **THEN** one place is launched for `study--cache` with its two notes, one for `study--wire` with its note, nothing for the others, and the position is 3720

#### Scenario: A note on a version of a correlation id

- **WHEN** ada's send in entry 3712 holds a note on a version of the id of `study--cache`, and one on a version of an id that no kept place has
- **THEN** one place is launched, for `study--cache` with its one note, and it names the origin that the drive's notes keep

#### Scenario: A send flume launches nothing for

- **WHEN** a send holds notes only on origins the drive's notes do not keep
- **THEN** nothing is launched, and the position moves to the read's last entry

#### Scenario: Two sends

- **WHEN** one read gives ada's sends in entries 3712 and 3800, each noting `elaboration:acme/study--cache`
- **THEN** two places are launched, one for each send

### Requirement: Each send is acted on once

Each owed launch SHALL be made once. A settle that finds a launch owed SHALL make it, and SHALL take it as made where the drive's store already holds its place, launched by an earlier settle. Two settles that read the same sends SHALL make one place for each owed launch.

#### Scenario: Two settles at once

- **WHEN** two settles at once read ada's send in entry 3712, noting `elaboration:acme/study--cache`
- **THEN** one place `study--cache-notes-3712` is launched, and the drive's notes owe nothing

#### Scenario: A settle that died after its write

- **WHEN** a settle wrote the position and the launch owed for entry 3712, and its command died before it launched, and the next watch's settle runs
- **THEN** that settle launches `study--cache-notes-3712`, and reads the sends after the position written

#### Scenario: A launch made before its owed entry was cleared

- **WHEN** the drive's notes owe the launch for entry 3712, and the fake drive store already holds the place `study--cache-notes-3712` launched
- **THEN** the next settle launches nothing, and the drive's notes owe nothing

### Requirement: The new place is launched as the earlier place's

The new place SHALL run the earlier place's kind, by its source and name, at its base's current revision, or the declaration that place's launch carried. It SHALL be in the same repository and drive, on the same base, at the same priority, with the same recipients and intent, and with no settings, holds or mark. Its launch SHALL name no stream: it takes its stream by the host's order, never the earlier place's. It SHALL keep the earlier place, its origin, the send's entry and its stem.

#### Scenario: The place launched for a send

- **WHEN** ada's send in entry 3712 notes a version of `elaboration:acme/study--cache`, which ran in `east` by its launch and is kept with `main`, priority 3 and the recipient `ops`, the host's selector of `match = { kind = "study" }` gives `stream = "talks"`, and the repository's `study` is now at version 2
- **THEN** a place of `study@2` is launched in `acme` on `main` in `talks`, from `host-kind`, and not in `east`, at priority 3 with the recipient `ops` and no holds, and status gives it the earlier place `study--cache`, its origin and entry 3712 (143, 203)

#### Scenario: A kind its launch carried

- **WHEN** the earlier place ran a kind its launch carried as a declaration
- **THEN** the new place's launch carries the same declaration

#### Scenario: The new place proposes under its own origin

- **WHEN** the new place's kind proposes, and the fake claim store names its origin `elaboration:acme/study--cache-notes-3712`
- **THEN** its stage's prompt names that origin, and the drive's notes keep it beside `elaboration:acme/study--cache`

### Requirement: The new place's name

The new place's name SHALL be the earlier place's stem joined to `notes-<entry>` by `-`, where `<entry>` is the send's entry. The stem SHALL be the earlier place's name, less the `-notes-<entry>` a place launched for notes ends with.

#### Scenario: A first send

- **WHEN** ada's send in entry 3712 notes a version that `study--cache` proposed
- **THEN** the new place is `study--cache-notes-3712`

#### Scenario: A send on what a place for notes proposed

- **WHEN** ada's send in entry 3800 notes a version that `study--cache-notes-3712` proposed
- **THEN** the new place is `study--cache-notes-3800`

### Requirement: The new place's brief carries the notes and what the earlier place proposed

The brief SHALL be one line that asks for new versions answering each note, proposed under the new place's own origin; then each note with its claim, version, paragraph, words, its selected words between the words before and after them, and its person; then the earlier place and its origin, with each version of the claim store's last round on that origin and the act that closed it, or each version that waits.

#### Scenario: The brief of two notes

- **WHEN** ada's send in entry 3712 holds a note on paragraph 2 of `a@1` and a note on the words "a drive" of paragraph 3 of `b@1`, and the fake claim store answers `elaboration:acme/study--cache` ended accepted by ada, closing `a@1` and `b@1`
- **THEN** the brief's first line asks for versions answering each note, then gives the note on `a@1` paragraph 2 with its words and ada, the note on `b@1` paragraph 3 with "a drive", then `study--cache` with its origin, and `a@1` and `b@1` accepted by ada

### Requirement: A launch whose brief cannot be filled stays owed

Where the claim store's round on the earlier origin cannot be read, the launch SHALL stay owed and SHALL be made at a later settle, once a read runs, with its brief whole.

#### Scenario: The round cannot be read

- **WHEN** a launch is owed for entry 3712, the fake claim store cannot read `elaboration:acme/study--cache` at one settle, and reads it ended accepted at the next
- **THEN** the first settle launches nothing and the launch stays owed, and the second launches `study--cache-notes-3712` with its brief whole

### Requirement: A refused launch is held with its words

A launch that is refused SHALL be held refused in the drive's notes with the refusal's words, and flume's log SHALL name the new place's name and the entry, and none of the words. It SHALL not be launched again.

#### Scenario: A base that no longer stands

- **WHEN** the earlier place's base `train/spring` stands neither at origin nor on the host, and ada's send in entry 3712 notes its version
- **THEN** the launch of `study--cache-notes-3712` is refused naming the base, the drive's notes hold it refused with those words, flume's log names `study--cache-notes-3712` and 3712 and not the words, and a later settle launches nothing for it

### Requirement: Status gives the notes of each drive

Status SHALL give, for each drive whose notes keep an origin, the position of each claims profile, the words of the last read that could not run, and each launch owed or refused with its earlier place, entry and words. It SHALL give a place launched for notes with the earlier place, its origin, the send's entry and the notes' count.

#### Scenario: Status of a drive's notes

- **WHEN** `local`'s position is 3720, a launch for entry 3800 is owed, and a launch for entry 3712 was refused
- **THEN** status gives `local` with the position 3720, the owed launch for 3800 and the refused one for 3712 with its words

#### Scenario: Status of a place launched for notes

- **WHEN** `study--cache-notes-3712` runs
- **THEN** status gives it launched for 2 notes sent in entry 3712 on what `study--cache` proposed under `elaboration:acme/study--cache`

### Requirement: A launch for notes waits while the merge queue cannot be read

A launch for notes that is refused since the merge queue could not be read, or since the host's fetcher refused the head of its base or the record of the repository's default branch, SHALL stay owed and be asked again at each settle, and flume's log SHALL say once that it waits, naming the new place and the entry.

#### Scenario: The merge queue away

- **WHEN** ada's send in entry 3712 is read while the merge queue cannot be read, three settles run before it can, and three more while the fetcher refuses the head of `main`
- **THEN** the launch stays owed and is not held refused, the log names it once, and the next settle launches `study--cache-notes-3712`

### Requirement: A launch that names an origin records it on the host

A launch that names a claims origin SHALL keep it in its drive's notes, events of the store of the host, with what launching the kind again needs: the claims profile, the repository's folder, the place, its kind and any declaration its launch carried, its name, base, priority, recipients and intent, and no stream. The entry SHALL stay after the place is tidied. A later launch that names the same origin SHALL replace it.

#### Scenario: An origin kept after the tidy

- **WHEN** `study--cache` is launched in `acme` on `main` in the stream `east` at priority 3 with the recipient `ops`, the fake claim store naming its origin `elaboration:acme/study--cache`, and the place is later dropped and tidied
- **THEN** the drive's notes hold `elaboration:acme/study--cache` with the claims profile, the repository's folder, the place, `study`, `cache`, `main`, 3 and `ops`, and no stream

#### Scenario: A later place of the same origin

- **WHEN** a second `study--cache` is launched after the first was tidied, on the base `trial`, and the fake claim store names the same origin
- **THEN** the drive's notes hold the origin once, with the second place and `trial`

#### Scenario: A kind that delivers no claims

- **WHEN** a kind none of whose stages delivers claims is launched
- **THEN** the drive's notes keep its origin, since its agent can propose
