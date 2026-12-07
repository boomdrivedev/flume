## MODIFIED Requirements

### Requirement: ack launched checks a command's start and becomes its command

`flume ack launched -- <program> [<argument>...]` SHALL take the start's identity and secret from its environment, compare the start's record with its environment, and write its word once in `ran/<identity>/launched.json`. Where they agree it SHALL become the program, unsetting `FLUME_AGENT` and `FLUME_SECRET` for a command; else it SHALL run nothing and exit non-zero, its word naming each variable that differed by name alone (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The launcher becomes the command

- **WHEN** the end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` launches a kind whose command stage's program writes its own environment and its process id and exits 3, on a scratch host whose flume host the kit serves and whose terminal is the printed command, and runs the printed line as a person would
- **THEN** the program runs as the launcher's own process, sees no `FLUME_AGENT` and no `FLUME_SECRET`, and exits 3, and the word says the start matched

#### Scenario: A start that differs

- **WHEN** the same test runs the printed line again for a second place, with a variable of the start's record changed in its environment
- **THEN** no program runs, the launcher exits non-zero, and its word names the variable and holds none of its value

#### Scenario: launched from outside a start

- **WHEN** the end-to-end test `launched_outside_a_start_runs_nothing` runs `flume ack launched -- /bin/echo hello` with no `FLUME_AGENT`
- **THEN** it is refused naming `FLUME_AGENT`, nothing prints `hello`, and the exit is non-zero

## ADDED Requirements

### Requirement: launch gives a model and an effort per program by --agent

`flume launch --agent [<stage>.]model.<program>=<name>` SHALL give one entry of a model's table of programs, and `--agent [<stage>.]effort.<program>=<word>` one entry of an effort's; the entries for one stage, or for every stage, SHALL build one table. A name and a table for one stage's model or effort SHALL be refused naming both, and an entry naming no program SHALL be refused naming the form (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: A model's table and an effort's at the launch

- **WHEN** the unit test `agent_settings_build_a_models_table_and_an_efforts` reads `--agent model.claude=opus --agent model.codex=gpt-5.5 --agent code.effort.claude=xhigh`
- **THEN** the launch's settings give every stage the model `{ claude = "opus", codex = "gpt-5.5" }` and code the effort `{ claude = "xhigh" }`

#### Scenario: A name and a table for one stage

- **WHEN** the same test reads `--agent code.model=opus --agent code.model.claude=sonnet`, then `--agent effort=high --agent effort.claude=max`, then `--agent model.=opus`
- **THEN** the first two are each refused naming both, and the third is refused naming the form
