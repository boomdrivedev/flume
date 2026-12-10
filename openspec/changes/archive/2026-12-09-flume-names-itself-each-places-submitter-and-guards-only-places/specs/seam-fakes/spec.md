# Spec Delta

## ADDED Requirements

### Requirement: The fake merge queue keeps each worktree's claim until its release

The fake merge queue SHALL keep each worktree's claim, with its branch, until its release, give the claims it holds, and log each claim and release. A test SHALL script it to refuse each claim, or each release, with its words, and to offer no claim, as a merge queue that holds none (`a-worktree-names-its-one-submitter`).

#### Scenario: Kept until released, and refused when scripted

- **WHEN** the test `the_fake_merge_queue_keeps_each_claim_until_its_release` claims a worktree on `fix/one` and releases it, then scripts each claim refused with words and claims again, then scripts no claim offered and claims again
- **THEN** the fake holds the claim until the release and none after, the scripted claim is refused in those words and held nowhere, the last is answered not offered, and the log gives the four calls in order

### Requirement: The fake submitter records each act

The fakes SHALL give a submitter that records each act it is asked, the act, the place and whether a submit is a retry, in order, and answers each made unless a test scripts its words (`a-worktree-names-its-one-submitter`).

#### Scenario: Acts recorded in order

- **WHEN** the test `the_fake_submitter_records_each_act` asks a fake submitter to claim a place's worktree, to submit it as a retry and to release it, then scripts its words and asks it to take a base
- **THEN** the first three are answered made, the take is answered with the scripted words, and the fake gives the four acts in order with their places and the retry
