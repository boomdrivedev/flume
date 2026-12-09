# Spec Delta

## ADDED Requirements

### Requirement: herdr starts a program in its hold

Where an agent's command carries hold words, the herdr profile SHALL link the kind's name in the start's own folder to the hold's program, and its agent start SHALL pass the hold's other words, then the launcher's words where the command carries them, then the program's absolute path, then the command's arguments. The pane's foreground SHALL then run the program the settings name, as for any program (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A program started in its hold

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` opens a command of the kind `amp` whose hold's words are a scratch script that writes its process id and its arguments and then execs what follows them, under the pinned herdr
- **THEN** the kind's link in the start's folder leads to the script, the script is given the program's absolute path and the command's arguments, the program the settings name runs in the script's process, and the open is taken

### Requirement: herdr runs a command in its hold

The herdr profile's line for a run SHALL give the run's hold words, then its program and its arguments, each word quoted whole, so the shell reads none of it (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A run's line led by its hold

- **WHEN** the unit test `a_runs_line_leads_with_its_holds_words` builds herdr's run line for a command whose hold's words are `/usr/bin/systemd-run --user --scope --` and whose program is `/bin/sh` with a script's path
- **THEN** the line holds the hold's words, then `/bin/sh`, then the path, each quoted whole

### Requirement: Rex starts a program in its hold

The Rex profile's start script SHALL exec `/usr/bin/env -i` with its variables, then the command's hold words, then the link or the run's program, then the arguments, so the hold's program runs in the block's own process and becomes the program (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A start script led by its hold

- **WHEN** the unit test `the_start_script_runs_the_program_in_its_hold` writes the start script of a command whose hold's words are `/usr/bin/systemd-run --user --scope --`
- **THEN** the script execs `/usr/bin/env -i` with its variables, then those words, then the link and the arguments, each quoted whole

### Requirement: The printed command prints the hold's words first

The printed-command profile's line SHALL give the command's hold words before the launcher's words and the program, for an agent's command and a run's alike (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A line led by its hold

- **WHEN** the profile test `the_printed_command_prints_the_holds_words_first` opens a command of `amp` whose hold's words are `/usr/bin/systemd-run --user --scope --`, naming the launcher `/opt/flume/bin/flume` with `ack launched --`, and runs a run's words under the same hold
- **THEN** the agent's line runs `/usr/bin/systemd-run --user --scope -- /opt/flume/bin/flume ack launched -- amp` in the place, and the run's line runs the hold's words before the run's program
