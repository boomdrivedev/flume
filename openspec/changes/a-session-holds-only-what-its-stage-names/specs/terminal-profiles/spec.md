# Spec Delta

## ADDED Requirements

### Requirement: A terminal gives the hook that tells it its agent's state

The terminal seam SHALL give, for a program's kind and an agent's environment, the command that the program runs at its session's start to tell the terminal its state, or none where the terminal needs none. The herdr profile SHALL give the one that its integration wrote under the program's configuration home, and refuse where it is not there. Rex and the printed command SHALL give none.

#### Scenario: herdr's integration stands

- **WHEN** herdr's profile is asked for the hook of `claude` under an account whose configuration home holds `hooks/herdr-agent-state.sh`
- **THEN** it gives the command that runs that file with `session`

#### Scenario: herdr's integration is missing

- **WHEN** the account's configuration home holds no such file
- **THEN** the stage is refused in words naming herdr's hook, the file and `herdr integration install claude`, and no pane opens

#### Scenario: A terminal with no hook

- **WHEN** the printed command and Rex are asked for the hook of `claude`
- **THEN** each gives none, and the start goes on
