# Spec Delta

## ADDED Requirements

### Requirement: The sends are boom sends' answer

The boom profile SHALL read the sends by `boom sends --after <entry> --json` on the drive, named with `--drive`. Exit 0 with a `boom-sends/1` answer SHALL give its `head` as the last entry and each send with its entry, person, time and notes, a note's origin the `reference` of its `elaboration`, or none where that is null. Any other exit or answer SHALL be a read that could not run, with boom's words.

#### Scenario: A send of two notes

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3720, holding ada's send in entry 3712 of a note on paragraph 2 of `a@1`, whose `elaboration` gives the reference `elaboration:acme/study--cache`, and a note with selected words whose `elaboration` is null
- **THEN** the read gives the last entry 3720 and the send with entry 3712, ada, its time and both notes, the first with the origin `elaboration:acme/study--cache`, the second with no origin and its selected words, the words before them and after them; and the stand-in recorded `sends`, `--after` with the position, `--json` and `--drive` with the drive

#### Scenario: No send after the position

- **WHEN** the stand-in boom exits 0 with a `boom-sends/1` answer whose `head` is 3670 and whose `sends` is empty
- **THEN** the read gives the last entry 3670 and no send

#### Scenario: Boom refuses the position

- **WHEN** the stand-in boom exits 2 with a `boom-refused/1` answer saying that `--after 9000` names an entry after the log, and then exits 3 with a `boom-not-run/1` answer
- **THEN** each read is one that could not run, with boom's words

## MODIFIED Requirements

### Requirement: The profile is held to the pinned boom by the claim store scenarios

The tree SHALL pin boom 0.38.0, and the tools layer SHALL hold the boom profile to the claim store's scenarios against it, over a scratch store of a scratch drive: an origin named, a round that waits, and rounds that end accepted, sent back with a note, and withdrawn, and the notes a person sent on an accepted version, read after a position.

#### Scenario: The claim store scenarios against boom

- **WHEN** the tools layer runs the claim store's scenarios against the pinned boom
- **THEN** each passes
