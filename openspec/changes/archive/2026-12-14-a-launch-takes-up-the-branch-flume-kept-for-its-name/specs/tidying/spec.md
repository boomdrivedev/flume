## MODIFIED Requirements

### Requirement: A branch goes only when its base holds its work

When a place goes, its branch SHALL go through the place seam's
remove-branch only when it holds no commit whose change its base lacks;
a branch it keeps SHALL be named once, in the answer to the act that
removed its place, and recorded among the host's own documents with the
place's repository, kind and name, the place and the branch's head. A
branch that remove-branch removes or reads gone SHALL take its record
with it (67; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A done round that keeps its branch

- **WHEN** a kind that does not land delivers a report under the place's own folder, is retried with words and delivers a second report by its write time, then is declared done
- **THEN** the place is removed with its folder, no submission is ever made, and the branch holding commits its base lacks is kept and named (S18, 123)

#### Scenario: A kept branch recorded

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied
- **THEN** the branch is kept and named, and the host's record of it, read by the repository and the branch, names the fix's repository, the kind `fix`, its name, its place and the branch's head (67; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A removed branch takes its record with it

- **WHEN** a record of a kept branch stands, a place on that branch goes with its base holding each change of it, and the tidy removes the branch
- **THEN** no record of the branch stands (67; `one-live-place-for-each-repository-kind-and-name`)
