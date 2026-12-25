# Spec Delta

## ADDED Requirements

### Requirement: A submission's record gives the hold it waits on

The merge queue seam SHALL give, with each submission that it reads, the hold on its target that keeps it waiting: the check, the file, and since when by the host's clock. It SHALL give none where no hold keeps it. The field SHALL be left out of the JSON while none, and SHALL read as none where it is absent (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: With a hold and without

- **WHEN** the unit test `a_submissions_branch_hold_round_trips` writes and reads a submission with a hold and one with none, and reads a submission written before the field
- **THEN** the first two read back unchanged, the second written with no `branch_hold`, and the third reads with none

### Requirement: The inbox gives the notice of a hold as no outcome

The merge queue seam's inbox SHALL give the notice of a hold that keeps a place's submission waiting, with the submission, the hold and the key to confirm it by, again until it is confirmed or the hold ends. The submission SHALL stay undecided, and a merge queue that sends no such notice SHALL give none (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Given until confirmed

- **WHEN** the test `the_fake_merge_queue_holds_a_branch` holds `main` with one place's submission, reads the place's inbox twice, confirms the notice by its key and reads the inbox again
- **THEN** the first two give the notice with the check and the file, the third gives nothing, and read-submission gives the submission waiting with the hold throughout

### Requirement: The type and the key of a held branch's end

The held state SHALL hold an end `of` `branch_held`, with its branch, its check, its file and since when the hold began. Its key SHALL be `branch-held/<branch>/<since>`, a branch name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A held branch's end

- **WHEN** the unit test `a_held_branchs_end_reads_back` writes and reads the end of a hold of `train/spring` since 1793288141, and reads its key
- **THEN** each reads back unchanged, the key as `branch-held/train/spring/1793288141`, naming the branch `train/spring`

#### Scenario: A key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `branch-held/main`, `branch-held//1` and `branch-held/main/one`
- **THEN** each is refused, naming the forms
