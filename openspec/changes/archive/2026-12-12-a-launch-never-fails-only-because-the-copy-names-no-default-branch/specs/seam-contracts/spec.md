## ADDED Requirements

### Requirement: Git's history records the default branch for a launch alone

Git's history SHALL give the record of a repository's default branch: a
call to `origin` that a launch, or a host's decision of an offer to
launch, alone makes, and only where the copy names none, after which the
default branch reads from the copy with no call. It SHALL be refused, naming the
remote's words and the command that records it, where `origin` is out
of reach. The count of the calls to a remote SHALL count each record
(`a-host-fetches-only-for-an-act-even-under-load`; 20, 126).

#### Scenario: The history's record

- **WHEN** the history scenarios give a repository whose `origin` holds the made default branch and whose copy names none, record its default branch, then read it, then make its copy name none again with `origin` out of reach and record it
- **THEN** the first read before the record gives none, the record gives the made default branch, the read after it gives the same, and the last record is refused naming `remote set-head origin` while the read gives none, against the fake history and against git (20, 126)

#### Scenario: The calls of a launch over a copy with no default branch

- **WHEN** a fix is launched over the fakes in a repository whose copy names no default branch, then 100 rounds of a settle and a status of every place run, six seconds of the fake host's clock apart, then a second fix is launched there
- **THEN** the fakes log one `record_default_branch`, at the first launch, and none for the rounds or the second launch
