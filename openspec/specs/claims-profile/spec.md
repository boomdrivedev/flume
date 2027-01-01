# claims-profile Specification

## Purpose
The claims seam's `boom` profile: what names a place's claims in Boom, how flume reads the person's round on it with `boom wait`, and which boom it needs (`boom-wait-returns-when-the-persons-round-ends`, `a-stage-that-proposes-waits-on-the-persons-round-in-boom`). In an elaboration, the origin is the elaboration's id in each of its places, and the profile withdraws what still waits once it is closed.

## Requirements

### Requirement: The round is boom wait's answer

The boom profile SHALL read a round by `boom wait --origin <origin> --timeout 0s --json` on the place's drive, named with `--drive`. It SHALL read the exit with its `boom-wait/1` answer: 0 accepted, 3 sent back and 4 dropped, each with its acts and their notes, and 5 waiting with the versions that wait. Any other exit or answer, `boom-not-run/1` among them, SHALL be a read that could not run, with boom's words. It SHALL read the entry that proposed a version as the `proposed_in` of `boom show`.

#### Scenario: Accepted

- **WHEN** the stand-in boom exits 0 with a `boom-wait/1` answer ended `accepted`, one act by ada in entry 12
- **THEN** the round reads ended accepted with that act, and the stand-in recorded `--origin`, `--timeout 0s`, `--json` and `--drive` with the place's drive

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

### Requirement: A round is found by the place's correlation id where boom takes one

The boom profile SHALL read from `boom wait --help`, once for each build of boom, whether boom takes `--correlation`. A round SHALL be read from one that does by the place's correlation id and by its origin too, and from an older boom by the origin alone. It SHALL go on while a version of either waits, and else be the last that ended, with the acts of both where they were one round (`a-version-names-the-intents-it-serves-beside-its-correlation-id`).

#### Scenario: A boom that takes a correlation id

- **WHEN** the help of the stand-in boom names `--correlation`, a version of the place's id was accepted, none names its origin, and the round is read twice
- **THEN** each read ended accepted, and the stand-in recorded `wait --help` once, and at each read `wait` with `--correlation` and then with `--origin`

#### Scenario: An older boom's round

- **WHEN** the help of the stand-in boom names no `--correlation`, and the round is read with a correlation id
- **THEN** the stand-in recorded `wait` with `--origin` alone

#### Scenario: A place that began under an older boom

- **WHEN** a boom that takes a correlation id gives, in turn, an accept under the origin and nothing under the id, a version that waits under the id, one that waits under each, and a send back under the id after the accept under the origin
- **THEN** the round ended accepted, then waits on the one, then on both, and then ended sent back, with the accept too only where the version sent back was proposed before it

#### Scenario: A boom that cannot be asked

- **WHEN** `boom wait --help` exits 1, and then 0
- **THEN** the round is a read that could not run and the profile says that boom takes no id, and then boom is asked again

### Requirement: The round on one version is boom wait's answer too

The boom profile SHALL read the round on one version by `boom wait --timeout 0s --json -- <version>` on the place's drive, as it reads the round on an origin. The tools layer SHALL hold that read to the pinned boom too, on a version sent back while another of its origin waits.

#### Scenario: The round on one version

- **WHEN** the round on `a@1` alone is read on the drive `dev`, and the stand-in boom exits 5 with a `boom-wait/1` answer whose `waiting` names `a@1`
- **THEN** the round reads waiting on `a@1`, and the stand-in recorded `--drive dev wait --timeout 0s --json -- a@1`

### Requirement: A version is withdrawn by boom withdraw

The boom profile SHALL read a version by `boom show --json` on the drive, named with `--drive`, before it withdraws it. It SHALL withdraw one whose `status` is `proposed` and whose `proposer` is an agent, by `boom withdraw` with the reason and that agent's `provenance` (`the-author-of-a-proposal-withdraws-it`). It SHALL ask boom no withdrawal of any other, which is closed or a person's.

#### Scenario: A version withdrawn

- **WHEN** the stand-in boom shows `a@1` proposed by an agent of the provenance `place study--cache, session 7`, and exits 0 at `boom withdraw`
- **THEN** the version is withdrawn, and the stand-in recorded `withdraw` with `--drive`, the reason, that provenance and `a@1`

#### Scenario: A version that is answered, or a person's

- **WHEN** the stand-in boom shows `a@1` accepted, and then proposed by ada
- **THEN** the first is closed and the second a person's, and the stand-in recorded no `withdraw` for either

### Requirement: Whether a person noted a version is boom show's answer

The boom profile SHALL read whether a person wrote a note on a version, sent or not, from the `notes` of `boom show --json` on the drive. An answer with no such field SHALL count as one with a note, so the version is left alone. Any other exit or answer SHALL be a read that could not run, with boom's words.

#### Scenario: A version with a note

- **WHEN** the stand-in boom shows `a@1` with no note, then with one, then with no field of notes, and then exits 3 with a `boom-not-run/1` answer
- **THEN** the first has no note, the next two count as noted, and the last could not run, with boom's words

### Requirement: A withdrawal that boom does not take is read again

Where `boom withdraw` does not exit 0, the boom profile SHALL read the version once more. One closed by then SHALL be closed, and any other SHALL be a withdrawal that could not run, with boom's words.

#### Scenario: A withdrawal that boom refuses

- **WHEN** the stand-in boom shows `a@1` proposed by an agent and refuses its withdrawal, and then exits 3 at `boom show` with a `boom-not-run/1` answer
- **THEN** each could not run, with boom's words, and the first read the version once more after the refusal

### Requirement: The files that move with the store are its log's

The boom profile SHALL name, for a drive, the log of Boom's store, `boom/stores/boom_<drive>/eventlog.db` under `$XDG_DATA_HOME`, else under `~/.local/share`, and the write-ahead file beside it.

#### Scenario: The files of a drive's store

- **WHEN** the unit test `the_files_of_a_store_are_its_log_under_the_data_folder` names the files of the drive `d1` with `XDG_DATA_HOME` set, and with it left out
- **THEN** the first is the log under that folder, and then under the home folder's `.local/share`

#### Scenario: An entry moves the pinned boom's log

- **WHEN** the tools layer's test `an_entry_moves_the_files_of_the_store_and_a_read_does_not` proposes a version with the pinned boom, and then reads its round
- **THEN** the files change at the proposal and not at the read

### Requirement: The boom the profile needs

The boom profile SHALL need boom 0.38.0 or later by SemVer precedence, the first to give `boom wait`. It SHALL read boom's version from `boom.version` beside the `boom` it runs, resolved through every link, and else from a `boom --version` line `boom <version>`. Where it finds an older boom or none, it SHALL refuse a place's origin, naming the version it found, or that it found none, and the version it needs (`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: An older boom

- **WHEN** the stand-in boom answers `boom --version` with `boom 0.29.3`
- **THEN** the profile refuses the place's origin naming 0.29.3 and 0.38.0

#### Scenario: A boom whose package names its version

- **WHEN** the stand-in boom answers `boom --version` with `boom revision <commit>, built by rustc 1.91.0 for aarch64-apple-darwin`, and `boom.version` beside it holds `0.40.0`
- **THEN** the profile names the place's origin, and asks boom no `--version` (`the_boom_profile_reads_booms_version_from_its_package` in `crates/flume/tests/profiles/claims_boom.rs`)

#### Scenario: A boom of a prerelease

- **WHEN** the unit test `booms_package_names_its_version_before_boom_version` reads a boom whose package names, in turn, `0.40.0-pre.1`, `0.38.0-pre.1` and `0.0.0`, and a boom of no package whose `boom --version` names `boom 0.38.0-rc.1`
- **THEN** the first is taken, each of the others is refused naming what it named and 0.38.0, and boom is asked `--version` for the last alone (`crates/flume/src/profiles/claims/boom/mod.rs`)

#### Scenario: A boom of no version

- **WHEN** the stand-in boom answers `boom --version` with a line that names its revision, and no `boom.version` is beside it
- **THEN** the profile refuses the place's origin, saying boom names no version and naming 0.38.0

### Requirement: A run of boom ends within 30 seconds

The boom profile SHALL give each run of boom 30 seconds, after which it ends the run with its process group. The read or the act that asked SHALL then be one that could not run, with words that say boom did not answer in that time (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A boom that stays silent

- **WHEN** the test `the_boom_profile_ends_a_boom_that_stays_silent` has the stand-in boom sleep, gives a run 1 second and reads the sends of a drive
- **THEN** the read could not run, saying that boom did not answer within 1 s and that flume ended it

### Requirement: The kinds of claims Boom keeps

The boom profile SHALL give the kinds of claims Boom keeps: invariant, decision, assumption, term, context, narrative and outline.

#### Scenario: The kinds

- **WHEN** the profile is asked the kinds of claims it keeps
- **THEN** it gives invariant, decision, assumption, term, context, narrative and outline

### Requirement: The profile is held to the pinned boom by the claim store scenarios

The tree SHALL pin boom 0.51.0, and the tools layer SHALL hold the boom profile to the claim store's scenarios against it, over a scratch store of a scratch drive: an origin named, a round that waits, and rounds that end accepted, sent back with a note, and withdrawn, a version withdrawn for the agent that proposed it, and the notes a person sent on an accepted version, read after a position, and an intent read with the claims accepted under it.

#### Scenario: The claim store scenarios against boom

- **WHEN** the tools layer runs the claim store's scenarios against the pinned boom
- **THEN** each passes

### Requirement: The sends are boom sends' answer

The boom profile SHALL read the sends by `boom sends --after <entry> --json` on the drive, named with `--drive`. Exit 0 with a `boom-sends/1` answer SHALL give its `head` as the last entry and each send with its entry, person, time and notes, a note's origin the `reference` of its `elaboration`, else its `correlation`, or none where it has neither. Any other exit or answer SHALL be a read that could not run, with boom's words.

#### Scenario: A send of two notes

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3720, holding ada's send in entry 3712 of a note on paragraph 2 of `a@1`, whose `elaboration` gives the reference `elaboration:acme/study--cache`, and a note with selected words whose `elaboration` is null
- **THEN** the read gives the last entry 3720 and the send with entry 3712, ada, its time and both notes, the first with the origin `elaboration:acme/study--cache`, the second with no origin and its selected words, the words before them and after them; and the stand-in recorded `sends`, `--after` with the position, `--json` and `--drive` with the drive

#### Scenario: A note on a version of a correlation id

- **WHEN** the stand-in boom gives a note whose `elaboration` is null and whose `correlation` is `8582483ba23ccfa3592caa6cab768bee`
- **THEN** the note's origin is that id

#### Scenario: No send after the position

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3670 and whose `sends` is empty
- **THEN** the read gives the last entry 3670 and no send

#### Scenario: Boom refuses the position

- **WHEN** the stand-in boom exits 2 with a `boom-refused/1` answer saying that `--after 9000` names an entry after the log, and then exits 3 with a `boom-not-run/1` answer
- **THEN** each read is one that could not run, with boom's words

### Requirement: An intent is boom intent show's answer

The boom profile SHALL find an intent's name in the `boom-intents/1` answer of `boom intents --json`, and read it by `boom intent show --json`, each on the drive, named with `--drive`. A name not listed SHALL be no intent, and any other exit or answer a read that could not run, with boom's words.

#### Scenario: The calls

- **WHEN** the test `the_boom_profile_reads_an_intent` reads an intent from the stand-in boom
- **THEN** the stand-in recorded both calls with `--drive` and the drive

#### Scenario: No such intent, and an older boom

- **WHEN** the same test asks for a name that is not listed, and then has the stand-in refuse `intents` as a boom of 0.38.0 does
- **THEN** the first says that no intent has the name and shows none, and the second is a read that could not run, with boom's words

### Requirement: An intent's words are its accepted version's

The words that the boom profile gives of an intent SHALL be the accepted version's subject, a blank line and its body, or the subject alone where it has no body, and their version that version's. Its claims SHALL be those whose status is `accepted`.

#### Scenario: An intent with two claims

- **WHEN** the test `the_boom_profile_reads_an_intent` has the stand-in boom list `checkout-is-quick` and show it with an accepted version, a newer one that waits, and two claims, one accepted and one proposed
- **THEN** the read gives the accepted version, its subject and body, and the accepted claim with its version

### Requirement: The boom profile gives the variable of an id

Where `boom wait --help` names `--correlation`, the boom profile SHALL give `BOOM_CORRELATION` with the id as the one variable of an agent whose place keeps it. Where it does not, or boom cannot be asked, the profile SHALL give none. It SHALL take that variable out of the environment of each `boom` that it runs itself (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: The variable

- **WHEN** the test `the_boom_profile_gives_the_variable_of_an_id` asks a boom that takes a correlation id for the variables of `elb-1`, and then reads a round with the variable set in flume's own environment
- **THEN** the profile gives `BOOM_CORRELATION=elb-1` alone, and the stand-in ran without it

### Requirement: The origin of an id

The boom profile SHALL make the origin `elaboration:<repository>/<id>` of an id, by which a version is named in a boom that takes no correlation id. `<repository>` SHALL be the repository that `boom query` finds for the repository's folder on the place's drive, asked once of each build of boom. It SHALL make none where Boom does not serve the folder, and SHALL say why where boom could not be asked or the id is not of the form that an elaboration's name takes.

#### Scenario: An origin of an id

- **WHEN** the test `the_boom_profile_makes_the_origin_of_an_id` has the stand-in find `acme` for a folder, and asks for the origin of one id twice
- **THEN** each is `elaboration:acme/<id>`, and boom was asked once

#### Scenario: No origin

- **WHEN** the same test has the stand-in refuse the folder with exit 2, and then exit 3
- **THEN** the first makes no origin, the second is a read that could not run, and boom is asked again

#### Scenario: A name that an elaboration cannot take

- **WHEN** the same test asks for the origin of `study--cache_1`
- **THEN** it is refused naming `study--cache_1` and the form of an elaboration's name, and boom is not asked

### Requirement: A repository that Boom does not serve

The boom profile SHALL say whether Boom serves the repository's folder, as `boom query` finds it there on the place's drive, and SHALL refuse with boom's words where it does not.

#### Scenario: Served, and not

- **WHEN** the test `the_boom_profile_says_whether_boom_serves_a_repository` has the stand-in find `acme` for a folder, and then refuse it with "boom query answers for a repository: name it with --repository, or register its remote with boom repo add"
- **THEN** the first is served, the second is refused with those words, and the stand-in recorded `boom query` run in the folder with `--drive` and the place's drive each time
