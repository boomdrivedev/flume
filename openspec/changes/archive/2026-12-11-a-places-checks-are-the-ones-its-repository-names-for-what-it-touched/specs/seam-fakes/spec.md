## ADDED Requirements

### Requirement: The fake merge queue gives its checks

The fake merge queue SHALL give a place's checks as `queue-checks
<base>`, the place's base after it, naming no tool, and SHALL log no
call for them, since forming a command is no act of the merge queue
(`code-outside-a-profile-names-no-tool`).

#### Scenario: The fake's checks asked

- **WHEN** a test asks the fake merge queue for the checks of a place on `main`
- **THEN** the answer is `queue-checks main`, the fake's log holds no call, and its record holds no submission
