## ADDED Requirements

### Requirement: The fake terminal runs a command

The fake terminal SHALL take a run as it takes an open, logging `run <identity> <location>` in place of `open`, keeping the run's command for a scenario to read, and reading and closing the run by the states a scenario scripts for its identity, as for an agent. The fake host SHALL name a fixed launcher, `/host/bin/flume`.

#### Scenario: A run kept and scripted

- **WHEN** the unit test `the_fake_terminal_keeps_a_run_and_scripts_its_state` runs a command under an identity, scripts its state stopped, and closes it
- **THEN** the log holds one `run` and no `open`, the run's command reads back whole, its state reads stopped, and a second run under the identity while it was live was refused

### Requirement: The fake store reads back the files of a place's folder

The fake store SHALL give, by `read_file`, the text of each file that `write_file` wrote or a scenario put under a place's folder, and none for any other path, logging `read_file <place> <path>`.

#### Scenario: A file put by a scenario

- **WHEN** the unit test `the_fake_store_reads_back_a_file_put_under_a_folder` puts `ran/<identity>/exit.json` under a place's folder of the fake store, as a run's script would write it
- **THEN** `read_file` gives its text, and a path the scenario put nothing at gives none
