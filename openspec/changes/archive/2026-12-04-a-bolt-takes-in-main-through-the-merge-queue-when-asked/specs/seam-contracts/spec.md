## ADDED Requirements

### Requirement: The merge queue's take

The merge-queue seam SHALL give take: given a place whose branch the
merge queue lands on and the revision its base stands at, the base,
named by its branch, submitted to the place's branch from the
repository with no worktree as its submitter, answered as a submit is
answered, with no wait on its verdict (117, 212; core.2).

#### Scenario: A take answered with no wait

- **WHEN** the seam's scenarios open `train/a` from `main`, move `main` on, and ask a profile to take `main` at its revision into `train/a`
- **THEN** the seam answers the submission it made with `main` as its branch and `train/a` as its target, undecided or decided, with no wait on its verdict (117, 212)

### Requirement: The merge queue's read-taken

The merge-queue seam SHALL give read-taken: given a repository, a
branch it lands on and that branch's base, the newest submission of the
base into the branch, whoever made it, with its state and the merge
queue's words, or none, or that it could not be read, never a
submission of the branch itself (99, 212; core.2).

#### Scenario: A take read until it lands

- **WHEN** a profile took `main` into `train/a`, and the seam's scenarios read-taken `train/a` from `main` until it is decided
- **THEN** each read gives that submission, its target `train/a`, until it reads landed with the commit `train/a` then stands at; and read-submission of `train/a` gives no submission of the take (99, 212)

#### Scenario: Nothing taken

- **WHEN** a profile opened `train/b` from `main` and took nothing into it
- **THEN** read-taken of `train/b` from `main` gives none (99, 212)

### Requirement: The types of a take

`flume-seams` SHALL hold `TakeHeld` on `HeldState`, `FixCause`'s take
causes and `EndOf::Take`, each written and read back by its round trip,
and a held state written before reading as holding no take (61, 203,
212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state with an open take, one with a landed take, a fix caused by a take's conflict and one by a take's failure, and an end of a take, and reads each back, and reads a held state written before this change
- **THEN** each reads as written, and the held state written before reads unchanged, holding no take (61)
