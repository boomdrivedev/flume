# Spec Delta

## ADDED Requirements

### Requirement: Status shows the hold that a submission waits on

Where the merge queue's record gives a hold that keeps the place's submission waiting, status SHALL give it with the submission, `branch_hold` with its check, file and since when in the JSON form, and one line naming the branch, the check and the file in the person's form. The place's state SHALL stay `submitted` (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: The JSON form

- **WHEN** the engine scenario "branch held: status shows the hold while it stands" reads the status of a fix whose base is held, and again once the hold ended
- **THEN** the first gives the submission with the hold's check, file and since when and the place's line `submitted`, and the second gives no hold

#### Scenario: The person's form

- **WHEN** the unit test `a_submissions_line_names_the_hold_it_waits_on` prints a submission held on `root:format` and `src/lib.rs` on `main`, and one with no hold
- **THEN** the first has a line naming `main`, `root:format` and `src/lib.rs`, and the second has none
