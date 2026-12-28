# Spec Delta

## MODIFIED Requirements

### Requirement: The profile is held to the pinned boom by the claim store scenarios

The tree SHALL pin boom 0.51.0, and the tools layer SHALL hold the boom profile to the claim store's scenarios against it, over a scratch store of a scratch drive: an origin named, a round that waits, and rounds that end accepted, sent back with a note, and withdrawn, and the notes a person sent on an accepted version, read after a position, and an intent read with the claims accepted under it.

#### Scenario: The claim store scenarios against boom

- **WHEN** the tools layer runs the claim store's scenarios against the pinned boom
- **THEN** each passes

## ADDED Requirements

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
