# Spec Delta

## ADDED Requirements

### Requirement: Git's history compares two revisions' files

Git's history SHALL give the newest commit that two revisions both hold, and whether two revisions hold the same files, each file's path, content and mode. Each SHALL answer none where it cannot be read, call no remote and start no git process (`flumes-reads-start-no-git-process`).

#### Scenario: The newest commit that both hold

- **WHEN** a branch is cut from a base, the base gains two commits, and the branch merges the first of them
- **THEN** the newest commit that both heads hold is that first commit

#### Scenario: A merge that takes the base's side

- **WHEN** a branch and its base each change one file, and the branch commits a merge of the base that holds the base's files
- **THEN** the merge and the base's revision hold the same files, and the branch's commit before the merge and that revision do not

#### Scenario: A revision the repository lacks

- **WHEN** either revision is one the repository does not hold
- **THEN** both reads answer none

### Requirement: The type of an end with nothing left to do

The held state SHALL hold the end of a place with nothing left to do with its words, keyed `over/nothing`. It SHALL serialize to JSON and back unchanged, its key SHALL be read back from its token alone, its recipients SHALL be each of the place's, and a notice SHALL carry it.

#### Scenario: The end round-trips

- **WHEN** held state that holds the end, for the recipients `east/planner` and `boomdrive`, is written and read back
- **THEN** it reads back equal, `over/nothing` reads back to its key, and the end is noticed and owed to both
