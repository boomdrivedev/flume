# Spec Delta

## ADDED Requirements

### Requirement: The exit that says nothing was left to do is read from the state's parameters

The kinds profile SHALL read a state's `nothing_exit` as an integer and give it with the state's parameters, none where the state gives none. Where it is no integer, or more than flume counts, it SHALL answer could not be read, naming `<path>.params.nothing_exit` (`the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing`).

#### Scenario: An exit, and none

- **WHEN** the profile test `a_command_stages_nothing_exit_is_read` reads update@1, whose `main.move` gives `nothing_exit = 3` and whose `main.fix` gives none
- **THEN** `main.move`'s parameters give 3, and `main.fix`'s give none

#### Scenario: An exit that is no integer

- **WHEN** the same test reads a declaration whose `main.move` gives `nothing_exit = "3"`, and another that gives 4294967299
- **THEN** each is answered as could not be read, naming `kinds.update.regions.main.states.move.params.nothing_exit`

## MODIFIED Requirements

### Requirement: A stage's prompt is read beside its declaration

The kinds profile SHALL read the `prompt` a stage-template state gives
as a simple stage's prompt is read, beside the declaration at the base's
revision or beside the launch's file, naming `<path>.params.prompt` where
it cannot be read, and SHALL ignore every other key of `params` weir does
not name but a command stage's `command` and a state's `nothing_exit`
(20, 23, C.2).

#### Scenario: A prompt the revision lacks

- **WHEN** a statechart kind's stage names `prompt = "prompts/test.md"` and the base's revision holds no such file
- **THEN** read-kinds answers could not be read, naming `kinds.persona.regions.stages.states.test.params.prompt` (20, C.2)
