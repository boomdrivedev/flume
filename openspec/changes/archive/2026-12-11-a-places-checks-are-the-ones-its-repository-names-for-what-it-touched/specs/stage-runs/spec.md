## ADDED Requirements

### Requirement: A prompt's checks are its merge queue's

A prompt's `{{checks}}` SHALL fill with the checks the place's bound
merge queue gives for the place. Where the repository binds no merge
queue, or the place has no branch, nothing SHALL fill it, and a stage
that asks for it SHALL stand refused naming `checks` with no agent
started. Filling it SHALL run nothing
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
`a-prompt-is-filled-whole-and-never-sent-with-a-blank`).

#### Scenario: Checks filled from the fake merge queue

- **WHEN** a stage whose prompt asks for `{{checks}}` starts in a place on `main` whose repository binds the fake merge queue
- **THEN** its agent's prompt holds `queue-checks main` where the prompt asked for it, and the fake merge queue's log holds no call for it

#### Scenario: No merge queue bound

- **WHEN** a stage whose prompt asks for `{{checks}}` is reached in a place whose repository binds no merge queue
- **THEN** it stands refused naming `checks`, and no agent is started
