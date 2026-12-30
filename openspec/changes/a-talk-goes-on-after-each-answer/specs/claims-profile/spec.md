# Spec Delta

## ADDED Requirements

### Requirement: The boom profile gives the variable of an id

The boom profile SHALL give `BOOM_CORRELATION` with the id as the one variable of an agent whose place keeps it. It SHALL take that variable out of the environment of each `boom` that it runs itself.

#### Scenario: The variable

- **WHEN** the test `the_boom_profile_gives_the_variable_of_an_id` asks for the variables of `elb-1`, and then reads a round with the variable set in flume's own environment
- **THEN** the profile gives `BOOM_CORRELATION=elb-1` alone, and the stand-in ran without it

### Requirement: An intent's end is the newest act that ended it

The boom profile SHALL give each act that ended or reopened an intent, done, canceled, rejected or reopened, with its entry in Boom's log, from the `boom intent show --json` that it reads.

#### Scenario: Done and then reopened

- **WHEN** the test `the_boom_profile_reads_an_intents_ends` has the stand-in show an intent done in entry 90 and reopened in entry 95, and another canceled in entry 91
- **THEN** the read gives both acts of the first with their entries, and the cancel of the second

### Requirement: A repository that Boom does not serve

The boom profile SHALL say whether Boom serves the repository's folder, as `boom query` finds it there on the place's drive, and SHALL refuse with boom's words where it does not.

#### Scenario: Served, and not

- **WHEN** the test `the_boom_profile_says_whether_boom_serves_a_repository` has the stand-in find `acme` for a folder, and refuse another with "boom query answers for a repository: name it with --repository"
- **THEN** the first is served, the second is refused with those words, and the stand-in recorded `boom query` run in each folder with `--drive` and the place's drive

## MODIFIED Requirements

### Requirement: The round is boom wait's answer

The boom profile SHALL read a round by `boom wait --correlation <origin> --timeout 0s --json` on the place's drive, named with `--drive`. It SHALL read the exit with its `boom-wait/1` answer: 0 accepted, 3 sent back and 4 dropped, each with its acts and their notes, and 5 waiting with the versions that wait. Any other exit or answer SHALL be a read that could not run, with boom's words. It SHALL read the entry that proposed a version as the `proposed_in` of `boom show`.

#### Scenario: Accepted

- **WHEN** the stand-in boom exits 0 with a `boom-wait/1` answer ended `accepted`, one act by ada in entry 12
- **THEN** the round reads ended accepted with that act, and the stand-in recorded `--correlation`, `--timeout 0s`, `--json` and `--drive` with the place's drive

#### Scenario: Sent back with notes

- **WHEN** the stand-in boom exits 3 with a `boom-wait/1` answer ended `sent_back`, its act naming two notes, one with selected words
- **THEN** the round reads ended sent back, each note with its name, claim, version, paragraph and words, and the second with its selected words, the words before them and after them

#### Scenario: Dropped by a withdrawal

- **WHEN** the stand-in boom exits 4 with a `boom-wait/1` answer ended `dropped`, one act `withdrawn` with a reason
- **THEN** the round reads ended dropped, its act a withdrawal with that reason

#### Scenario: Still waiting

- **WHEN** the stand-in boom exits 5 with a `boom-wait/1` answer whose `waiting` names `a@1`
- **THEN** the round reads waiting on `a@1`

#### Scenario: The entry of a version

- **WHEN** the stand-in boom answers `boom show --json -- a@1` on the place's drive with a `boom-show` object whose `proposed_in` is 3711, or refuses
- **THEN** the profile gives entry 3711 for `a@1`, or boom's words

#### Scenario: Boom could not run

- **WHEN** the stand-in boom exits 3 with a `boom-not-run/1` answer, and then boom is on no folder of `PATH`
- **THEN** each read is one that could not run, the first with boom's words and the second naming boom

### Requirement: The boom the profile needs

The boom profile SHALL need the first boom whose `boom wait` takes `--correlation`, or a later one by SemVer precedence. It SHALL read boom's version from `boom.version` beside the `boom` it runs, resolved through every link, and else from a `boom --version` line `boom <version>`. Where it finds an older boom or none, it SHALL refuse the launch, naming what it found and the version it needs (`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: An older boom

- **WHEN** the stand-in boom answers `boom --version` with `boom 0.29.3`
- **THEN** the profile refuses the launch naming 0.29.3 and the version it needs

#### Scenario: A boom whose package names its version

- **WHEN** the stand-in boom answers `boom --version` with `boom revision <commit>, built by rustc 1.91.0 for aarch64-apple-darwin`, and `boom.version` beside it holds the pinned version
- **THEN** the profile takes the launch, and asks boom no `--version` (`the_boom_profile_reads_booms_version_from_its_package` in `crates/flume/tests/profiles/claims_boom.rs`)

#### Scenario: A boom of a prerelease

- **WHEN** the unit test `booms_package_names_its_version_before_boom_version` reads a boom whose package names, in turn, a prerelease of a minor version after the needed one, a prerelease of the needed one and `0.0.0`, and a boom of no package whose `boom --version` names a prerelease of the needed one
- **THEN** the first is taken, each of the others is refused naming what it named and the version it needs, and boom is asked `--version` for the last alone (`crates/flume/src/profiles/claims/boom/mod.rs`)

#### Scenario: A boom of no version

- **WHEN** the stand-in boom answers `boom --version` with a line that names its revision, and no `boom.version` is beside it
- **THEN** the profile refuses the launch, saying boom names no version and naming the version it needs

### Requirement: The profile is held to the pinned boom by the claim store scenarios

The tree SHALL pin a boom that takes `--correlation`, and the tools layer SHALL hold the boom profile to the claim store's scenarios against it, over a scratch store of a scratch drive: a repository served, a round that waits and rounds that end in each way, a version withdrawn, the notes that a person sent, read after a position, and an intent read with its claims and the acts that ended it.

#### Scenario: The claim store scenarios against boom

- **WHEN** the tools layer runs the claim store's scenarios against the pinned boom
- **THEN** each passes

### Requirement: The sends are boom sends' answer

The boom profile SHALL read the sends by `boom sends --after <entry> --json` on the drive, named with `--drive`. Exit 0 with a `boom-sends/1` answer SHALL give its `head` as the last entry and each send with its entry, person, time and notes, a note's origin the `correlation` of the version that it is on, or none where that is null. Any other exit or answer SHALL be a read that could not run, with boom's words.

#### Scenario: A send of two notes

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3720, holding ada's send in entry 3712 of a note on paragraph 2 of `a@1`, whose `correlation` is `elb-1`, and a note with selected words whose `correlation` is null
- **THEN** the read gives the last entry 3720 and the send with entry 3712, ada, its time and both notes, the first with the origin `elb-1`, the second with no origin and its selected words, the words before them and after them; and the stand-in recorded `sends`, `--after` with the position, `--json` and `--drive` with the drive

#### Scenario: No send after the position

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3670 and whose `sends` is empty
- **THEN** the read gives the last entry 3670 and no send

#### Scenario: Boom refuses the position

- **WHEN** the stand-in boom exits 2 with a `boom-refused/1` answer saying that `--after 9000` names an entry after the log, and then exits 3 with a `boom-not-run/1` answer
- **THEN** each read is one that could not run, with boom's words

### Requirement: The round on one version is boom wait's answer too

The boom profile SHALL read the round on one version by `boom wait --timeout 0s --json -- <version>` on the place's drive, as it reads the round on an id. The tools layer SHALL hold that read to the pinned boom too, on a version sent back while another of its origin waits.

#### Scenario: The round on one version

- **WHEN** the round on `a@1` alone is read on the drive `dev`, and the stand-in boom exits 5 with a `boom-wait/1` answer whose `waiting` names `a@1`
- **THEN** the round reads waiting on `a@1`, and the stand-in recorded `--drive dev wait --timeout 0s --json -- a@1`

## REMOVED Requirements

### Requirement: The origin is Boom's repository and the place's name

**Reason**: A place's claims carry one opaque id, which flume gives (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).
**Migration**: `launching` says which id a place keeps, and "A repository that Boom does not serve" what is refused.
