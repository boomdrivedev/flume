# Spec Delta

## ADDED Requirements

### Requirement: A base place whose submission waits on a held branch is told of

Where a hold on its base keeps a base place's submission waiting, the settle SHALL tell the base place's recipients once for the hold, read from the merge queue's record, since no inbox gives an outcome of a submission by name. It SHALL launch no fix for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A submission by name

- **WHEN** the engine scenario "branch held: a base place's submission is told of from the record" holds `main` with the submission of `train--spring` open, and settles twice
- **THEN** its recipient is delivered one end naming `main`, the check and the file, no fix is launched, and nothing is confirmed

### Requirement: A base place whose take waits on its own held branch is told of

Where a hold on a base place's own branch keeps its open take waiting, the settle SHALL tell the base place's recipients once for the hold. The take SHALL stay open, and no fix SHALL be launched for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: A take behind a hold

- **WHEN** the engine scenario "branch held: a base place's take is told of from the record" holds `train/spring` with a take of `main` open, settles twice, ends the hold and lets the take land
- **THEN** the recipient is delivered one end naming `train/spring`, the check and the file, the take has no verdict until it lands, and no fix is launched
