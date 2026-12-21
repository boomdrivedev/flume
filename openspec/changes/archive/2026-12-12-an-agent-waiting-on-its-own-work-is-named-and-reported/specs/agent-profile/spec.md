## ADDED Requirements

### Requirement: The Claude Code profile names each task of its own work

The Claude Code profile SHALL give each task of its own work that runs, read from the start's own part of the transcript: a shell or an agent started in the background and not finished, a shell Claude Code moved there at its bound among them, by its task's id, with the `description` of the call that started it and that call's time by the host's clock, each none where the transcript gives none (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A shell moved into the background at its bound

- **WHEN** the unit test `a_shell_moved_into_the_background_is_named` reads a transcript whose Bash call `Pin resvg and add export`, made at `2026-12-11T23:42:03.770Z`, timed out after 120 000 milliseconds into the background task `bxkqrt10o`, with no notification of its end
- **THEN** own work reads yes and its one task is `bxkqrt10o`, described `Pin resvg and add export`, since `2026-12-11T23:42:03Z`; once the transcript holds the task's notification, it names none
