## REMOVED Requirements

### Requirement: The profile is held to the pinned boom

**Reason**: Its scenario "The claims scenarios against boom" is named for the claim store's scenarios, apart from the claims scenario of the hand-overs in flight; a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "The profile is held to the pinned boom by the claim store scenarios" holds its SHALL and scenario in their words, the scenarios named the claim store's.

## ADDED Requirements

### Requirement: The profile is held to the pinned boom by the claim store scenarios

The tree SHALL pin boom 0.38.0, and the tools layer SHALL hold the boom profile to the claim store's scenarios against it, over a scratch store of a scratch drive: an origin named, a round that waits, and rounds that end accepted, sent back with a note, and withdrawn.

#### Scenario: The claim store scenarios against boom

- **WHEN** the tools layer runs the claim store's scenarios against the pinned boom
- **THEN** each passes
