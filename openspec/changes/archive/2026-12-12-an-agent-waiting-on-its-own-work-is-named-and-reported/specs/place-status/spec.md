## ADDED Requirements

### Requirement: Status names an agent's own work

Status SHALL give a place's current agent's `own_tasks`: each task of its own work its profile names, with `id`, `description`, `since` and `running`, how long it had run when status read the place. The person's form SHALL say `its own work running` after the state of an agent read waiting whose own work runs, and SHALL give a line `own work: the task <id> (<description>), running <age>` for each task (`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`).

#### Scenario: An agent waiting on a background task

- **WHEN** status is asked of a fix whose code agent delivered and is read waiting with its own work running, the task `b1` described `run the suite` since 16 hours and 8 minutes before
- **THEN** the agent's `own_tasks` gives `b1` with its description, its `since` and `running` 58 080, and the person's form gives `waiting, its own work running` and `own work: the task b1 (run the suite), running 16h 8m`

#### Scenario: An agent with no own work

- **WHEN** status is asked of a place whose agent is read waiting with no own work
- **THEN** `own_tasks` is empty, and the person's form gives no own-work line
