## ADDED Requirements

### Requirement: A stage that waits for room counts from its entry

Where the first start of a stage since it last delivered waits for room, the stage SHALL have started, for its deliverable, when it came to wait: its count SHALL hold the branch's head, the time and the lines of `made.jsonl` then, and the start made later SHALL carry it. A start made at once SHALL count from itself (25, 70).

#### Scenario: What lands while a session waits for room is its own

- **WHEN** the conformance scenario "a session entered while the host has no room counts what the place commits while it waits" enters build again on a host with no room, a commit lands on the place's branch while build's session waits, and then the host has room and the session's agent makes no commit and goes quiet
- **THEN** the session delivers on the commit made while it waited, and where nothing was committed since it came to wait, it does not deliver on a commit made before (25, 70)
