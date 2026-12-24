# Spec Delta

## MODIFIED Requirements

### Requirement: A place with nothing left to do tells every recipient

The end of a landing place that held no change SHALL be recorded once, keyed `over/nothing`, in the write that makes its work over, in place of `over/done`. It SHALL reach each recipient, a role's address among them, by a notice, a wait or the inbox as a stage's end does. Its words SHALL say that nothing was left to do and name the base, its revision and the branch's last commit in full (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A launcher in a pane

- **WHEN** a place launched with the recipient `ops`, which waits in the fake terminal, ends with no change
- **THEN** `ops` gets a notice of `over/nothing` that says nothing was left to do, its inbox gives the end with the base, its revision, and the full id of the commit that the branch stood at, and no end `over/done` is recorded

#### Scenario: A launcher that waits

- **WHEN** a caller confirmed the place's earlier ends and waits on it as it ends with no change
- **THEN** the wait answers with `over/nothing` and exits 0

#### Scenario: A role alone

- **WHEN** the place's one recipient is `east/planner`, which its source declares with a run
- **THEN** a run of `east/planner` is launched for the end, and the tidied place's document stays until the end is confirmed

#### Scenario: A settle repeated

- **WHEN** the place is settled again after the end was recorded
- **THEN** no second end is recorded and nothing more is committed to the store
