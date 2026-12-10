## MODIFIED Requirements

### Requirement: herdr starts a program in its hold

Where an agent's command carries hold words, the herdr profile SHALL link the kind's name to the hold's program in a second folder of the start's own, and lead the pane's `PATH` with that folder. The start's folder SHALL link the kind's name to the program the settings name, or to flume's launcher where the command carries its words, as for a start with no hold. Its agent start SHALL pass the hold's other words, then `/usr/bin/env` with `PATH` set to the start's folder and then the command's `PATH`, then the absolute path of the kind's link in the start's folder, then the launcher's other words and the program's absolute path where the command carries the launcher's words, then the command's arguments. So the program runs in its hold, and the first of the kind's name on its `PATH` is the program, as for a start with no hold. The pane's foreground SHALL then run the program the settings name, as for any program (`every-process-of-a-stages-agent-ends-with-the-agent`, `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A program started in its hold

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` opens a command of the kind `amp` whose hold's words are a scratch script that writes its process id and its arguments and then execs what follows them, under the pinned herdr
- **THEN** the kind's link in the hold's folder leads to the script, the kind's link in the start's folder leads to the program, the script is given `/usr/bin/env`, the program's `PATH`, the start's link and the command's arguments, the program the settings name runs in the script's process, the first `amp` on the program's `PATH` is the program, and the open is taken
