## ADDED Requirements

### Requirement: herdr runs a command in a pane

The herdr profile SHALL make a run's pane as it makes an agent's: in the place, with the run's environment and the pane shell that sets flume's `PATH`. Once the shell is at its prompt, it SHALL run the start's words by `herdr pane run <id> <line>`, each word quoted so the shell reads none of it, never by `agent start`. The run SHALL read working while the pane runs it, and stopped once the pane is gone or its shell is foreground again.

#### Scenario: A line the shell reads none of

- **WHEN** the unit test `a_runs_line_quotes_each_word` builds herdr's run line for words holding a space, a quote, `$HOME`, a backtick and `;`
- **THEN** the line holds each word quoted whole, and a POSIX shell reading it gives back the words as given

#### Scenario: A command in a pane

- **WHEN** the tools test `a_command_runs_in_a_herdr_pane` runs a script that prints a line, waits, and exits 3, on a herdr server the test starts
- **THEN** the run's state reads working while the script waits and stopped once it ended, the pane showed its line, and herdr started no agent

### Requirement: Rex runs a command in a block

The Rex profile SHALL run a run's words in a block as any program, its start script running them in the place under the run's environment, with no agent kind checked, and SHALL read the block's state as it reads an agent's (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A command in a block

- **WHEN** the tools test `a_command_runs_in_a_rex_block` runs a script that prints a line, waits, and exits 3, on a Rex server the test starts
- **THEN** the run's state reads working while the script waits and stopped once it ended, and Rex was asked for no agent

### Requirement: The printed command prints a run

The printed-command profile SHALL answer a run with its line for a person to run in the place, its environment kept in the file beside it, as for an agent's command, and SHALL read the run's state as unknown (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: A run printed

- **WHEN** the profile test `the_printed_command_prints_a_run` runs a command start's words
- **THEN** the answer is a printed line that names its environment file and runs the words in the place, the file holds `FLUME_AGENT` and `FLUME_SECRET`, and the run's state reads unknown
