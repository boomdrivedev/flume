## MODIFIED Requirements

### Requirement: herdr starts a program in its hold

Where an agent's command carries hold words, the herdr profile SHALL link the kind's name to the hold's program in a second folder of the start's own, which leads the pane's `PATH`. Its agent start SHALL pass the hold's other words, then `/usr/bin/env` with the agent's `PATH`, then the start's own link of the kind's name, then the words that follow that name in a start with no hold. The pane's foreground SHALL then run the program (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A program started in its hold

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` opens a command of the kind `amp` whose hold's words are a scratch script that writes its process id and its arguments and then execs what follows them, under the pinned herdr
- **THEN** the kind's link in the hold's folder leads to the script, the script is given `/usr/bin/env`, the agent's `PATH`, the start's link and the command's arguments, the program the settings name runs in the script's process, and the open is taken

## ADDED Requirements

### Requirement: herdr runs a held program under the PATH of a start with no hold

The herdr profile SHALL give a held start's program the `PATH` of a start with no hold: the start's own folder, whose link of the kind's name leads to the program or to flume's launcher, then the command's `PATH`. So the first of the kind's name on the program's `PATH` is the program that the start's record names (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A held program's PATH

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` reads the `PATH` that the stand-in program kept
- **THEN** the `PATH` is the start's folder, then the command's `PATH`, the kind's link in the start's folder leads to the program, and the first `amp` on the `PATH` is the program
