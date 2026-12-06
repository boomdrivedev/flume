## ADDED Requirements

### Requirement: A command stage's command read through weir's crate

The kinds profile SHALL read a state's `command` as a list of words, and find a program word that holds `/` beside the declaration as a prompt's path is found, giving it as the repository's path or the host's absolute path. Where the command is no list of words, or its program file is absent, it SHALL answer could not be read, naming `<path>.params.command` (`the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing`).

#### Scenario: A program in the repository

- **WHEN** a repository's `.config/flume.toml` declares update@1, whose `main.move` gives `command = ["bin/move", "{{params}}"]`, its base's revision holding `.config/bin/move`, and the profile test `a_command_stages_program_is_read_beside_its_declaration` reads it
- **THEN** the stage's command gives the program `.config/bin/move` in the repository and the argument `{{params}}` unfilled

#### Scenario: A program in a package, and one the revision lacks

- **WHEN** the same test reads update@1 from a host's package holding `bin/move`, and then from a repository whose base's revision holds no `.config/bin/move`
- **THEN** the first gives the program by its absolute path in the package's folder, and the second answers could not be read, naming `kinds.update.regions.main.states.move.params.command`

#### Scenario: A command that is no list of words

- **WHEN** the same test reads a state whose `command = "bin/move {{params}}"`
- **THEN** read-kinds answers could not be read, naming `<path>.params.command`

## MODIFIED Requirements

### Requirement: A stage's prompt is read beside its declaration

The kinds profile SHALL read the `prompt` a stage-template state gives
as a simple stage's prompt is read, beside the declaration at the base's
revision or beside the launch's file, naming `<path>.params.prompt` where
it cannot be read, and SHALL ignore every other key of `params` weir does
not name but a command stage's `command` (20, 23, C.2).

#### Scenario: A prompt the revision lacks

- **WHEN** a statechart kind's stage names `prompt = "prompts/test.md"` and the base's revision holds no such file
- **THEN** read-kinds answers could not be read, naming `kinds.persona.regions.stages.states.test.params.prompt` (20, C.2)

### Requirement: A held statechart kind is read back the same

The kinds profile SHALL read a held statechart kind's text and the text
of the templates flume binds back into the engine's types through
`weir-kinds`, each statechart kind of the templates' text a template by
its name, the same texts always giving the same statechart and
templates, or refuse naming why (21, 85, 176).

#### Scenario: Read back twice

- **WHEN** persona's held text and the templates' text are read back twice
- **THEN** each read gives the same statechart and the templates `stage` and `command`, equal to the statechart read-kinds gave at the launch (21, 85)

#### Scenario: The stage template's text alone

- **WHEN** the profile test `a_held_statechart_reads_back_the_same` reads persona's held text back with the stage template's text alone, as a place held it before flume bound `command`
- **THEN** the read gives the template `stage` alone, and the same statechart
