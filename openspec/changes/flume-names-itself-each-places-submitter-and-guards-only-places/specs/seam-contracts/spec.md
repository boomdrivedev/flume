# Spec Delta

## ADDED Requirements

### Requirement: The merge queue's claim of a worktree and its release

The merge-queue seam SHALL give claim-worktree: a place's worktree claimed, with its branch, for flume host as its one submitter, answered taken, or refused with the merge queue's words. It SHALL give release-worktree: that claim ended, answered released, or refused with its words. A profile that offers neither SHALL answer each not offered, and the core SHALL then ask that place's claim no more while flume host runs (`a-worktree-names-its-one-submitter`).

#### Scenario: A claim stands until its release

- **WHEN** the seam's claim scenario `a claim stands until its release` claims a place's worktree on `fix/one`, claims it again, and then releases it
- **THEN** each claim is answered taken, the release is answered released, and a submit of the place after the release is taken as one from a worktree no claim names

#### Scenario: A profile that offers no claim

- **WHEN** the engine scenario `submitters: a merge queue that offers no claim is asked once` launches a fix over a fake merge queue scripted to offer no claim, and settles it twice
- **THEN** the launch is taken, its first stage starts, and the fake logged one claim, at the launch, and none at the settles

### Requirement: The submitter is a seam that flume host holds

`flume-seams` SHALL hold the submitter seam: one act of a place's submitter, a claim of its worktree, a submit with whether it is a caller's retry, a take or the release of its claim, named by the act and the place, answered once made or with the words why not. flume host's client SHALL ask flume host's socket for each act, and the fakes SHALL record each act (`a-worktree-names-its-one-submitter`).

#### Scenario: Each act through the seam

- **WHEN** the unit test `a_commands_retry_is_submitted_by_flume_host` retries a delivered place's submission through an engine whose submitter is flume host's client
- **THEN** flume host's engine made the submit, and the command's engine made no call of the merge-queue seam's submit

### Requirement: The types of a worktree's claim and a submitter's act

`flume-seams` SHALL hold a claim's answer, taken, refused with its words or not offered; a release's answer, released, refused with its words or not offered; and a submitter's act, its act and its place, a submit's with whether it is a retry. Each SHALL be written and read back by its round trip (`a-worktree-names-its-one-submitter`).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each answer of a claim and of a release, and each act of a submitter, and reads each back
- **THEN** each reads as written
