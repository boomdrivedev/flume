# Spec Delta

## MODIFIED Requirements

### Requirement: A command is filled from the launch's parameters alone

Each word of a command SHALL have `{{params}}` filled with the absolute path of the place's own `params` file, and nothing else filled. flume SHALL put no word of the parameters in a command's words, a prompt or an event, and SHALL run no word of a command through a shell's reading (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: The run's words

- **WHEN** update@1 is launched with a parameters file
- **THEN** the run's words are the program's path, `--level` and the path of the place's `params`, and neither the run's prompt nor any event committed holds the parameters' text
