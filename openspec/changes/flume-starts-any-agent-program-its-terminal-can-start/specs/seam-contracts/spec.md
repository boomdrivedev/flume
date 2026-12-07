## MODIFIED Requirements

### Requirement: The types of streams, pools and a start's record

The seams SHALL pass one type each for a stream, a pool, its strategy and its accounts, an account chosen and where from, a move between accounts, an intent's naming the program whose account moved, an intent's affinity with an account for each program and the program its last agent ran, and a start's record of what its agent runs under, held as the start's `start_record` and holding digests and no value; each SHALL serialize to JSON and back unchanged (143 to 147, 153, 161).

#### Scenario: A held state with a stream, an account and a record

- **WHEN** a held state whose place has a stream with `from`, an intent, and a start with an account and a start's record is written and read
- **THEN** it reads back unchanged, and the record holds each variable's digest and no value (143 to 147, 161)

#### Scenario: An affinity of two programs

- **WHEN** an affinity holding an account for `agent` and one for `other`, and an intent's move for `agent`, is written and read
- **THEN** it reads back unchanged, and it once left the move's `from` for `agent` and never for `other` (147, 153)

#### Scenario: An affinity with its last program

- **WHEN** the unit test `an_affinity_keeps_its_last_program` writes and reads an affinity whose last program is `other`, and reads and writes again the JSON of an affinity written before, which names no last program
- **THEN** the first reads back with `other` as its last program; the second reads with none and is written again with no field for it

## ADDED Requirements

### Requirement: The agent seam says which parts its profile builds

The agent seam SHALL give, for its program, which of the parts a profile may degrade its profile builds from the program's own record; every other part is degraded, read as its part says. None SHALL be built by default. Whether a profile offers send-back, on-quiet and deliver, reports windows and reads its mode back SHALL be read from its parts, and a part not built SHALL be answered the lesser way where it is asked (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that builds no part

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_builds_no_part` asks an agent profile that keeps the seam's defaults for its parts
- **THEN** each of the sixteen is degraded, in their order, each with how flume reads it; and it offers neither send-back, on-quiet nor deliver, reports no windows and reads no mode back

#### Scenario: A profile's answers agree with its parts

- **WHEN** the agent seam's scenarios run against a profile: the fake agent building every part, starting through the launcher, reading the five from its terminal, carrying none, taking no own settings, passing no instructions, reporting no windows and offering no hooks
- **THEN** its parts name each of the sixteen once; send-back, on-quiet, deliver, windows and the mode's read-back are offered exactly where its parts build them; and each part it does not build answers the lesser way: started, received, asking, own work, ended, spent and windows unknown, last words none, guard and carry not offered, own settings given refused and no key reserved

### Requirement: The type of a part

The seams SHALL pass one type for a part a profile may degrade, which SHALL serialize to its word and back unchanged: `started`, `received`, `asking`, `own_work`, `ended`, `last_words`, `spent`, `windows`, `send_back`, `guard`, `on_quiet`, `deliver`, `mode`, `instructions`, `carry` or `own_settings`. A word that is no part SHALL be refused naming it. Each part SHALL give its name and how flume reads it where its profile does not build it, naming no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: Each part written and read

- **WHEN** the unit test `each_part_reads_back_from_its_word` writes each of the sixteen parts to JSON and reads it back, and reads the word `colour` as a part
- **THEN** each reads back unchanged from its word, and `colour` is refused naming it

#### Scenario: A part's name and its lesser reading

- **WHEN** the same test reads the names of `send_back`, `own_work` and `own_settings`, and how flume reads `carry`, `own_work` and `started` where a profile does not build them
- **THEN** the names are `send-back`, `own work` and `own settings`; carry reads as not offered, a stage whose agent stopped at its account's usage limit starting afresh; own work as read from the terminal, none once two settles a minute or more apart read the agent waiting; and started as read from flume's launcher, once the terminal reads the program running in the process its word names

### Requirement: The agent seam takes a model or refuses it, and names its program's kind

The agent seam SHALL say whether its program takes a name as its model, refusing every name by default in words saying its profile names no way to give a model. It SHALL name its program's kind, by which a terminal that starts a known agent program names it, none by default. Its command SHALL pass the model the settings hand it as its profile's way gives it, and none where they give none (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A profile that keeps the seam's defaults

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_takes_no_model` asks an agent profile that keeps the seam's defaults of the model `large` and its kind
- **THEN** it refuses `large` in words naming it, and names no kind

#### Scenario: The fake's models over the seam's scenarios

- **WHEN** the agent seam's scenarios run against the fake agent, once taking every model and once scripted to take none
- **THEN** the first takes `large` and its command passes `--model large`, the second refuses `large` in the seam's default words, and each names the kind `agent`

### Requirement: The settings carry a model and an effort per program

`Settings` SHALL carry its model and its effort each as one value or a table of programs, each taken whole by `Settings::under`, the agent's entry its program's. Each SHALL serialize to JSON as the string or the object it was written as, and read back unchanged. A held state written before SHALL read its model and effort as it did, and a table that names no program SHALL be refused where it is read (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: A held state with a model's table and an effort's

- **WHEN** the unit test `a_held_state_with_a_models_table_and_an_efforts` writes and reads a held state whose launch gives the model `{ agent = "large", other = "small" }` and the effort `{ agent = "high" }`, and whose kind gives the model `medium`
- **THEN** it reads back unchanged, the entry for `agent` is `large` and for `nonesuch` none, and a state written with the model `"medium"` alone reads it as one value

#### Scenario: A table that names no program

- **WHEN** the same test reads a model from the JSON object `{}`
- **THEN** it is refused, saying the table names no program

### Requirement: The terminal seam says whether it starts a kind

The terminal seam SHALL say whether it can start a program of a kind now, under the login environment with a given environment over it, starting every kind by default, a refusal in its tool's words (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: A terminal that keeps the seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_starts_every_kind` asks a terminal profile that keeps the seam's default whether it starts `agent` and `amp`
- **THEN** it starts each

### Requirement: An agent's command carries the launcher's words

An agent's command SHALL carry the words that run its program through flume's launcher: the launcher's program and its arguments, after which a terminal puts the program and its arguments. It SHALL carry none by default, left out of the JSON while none, and none in a command written before (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A command with the launcher's words and one without

- **WHEN** the unit test `a_command_carries_the_launchers_words` writes and reads a command naming the launcher `/opt/flume/bin/flume` with `ack launched --`, and one naming none, and reads a command written before
- **THEN** each reads back unchanged, the second's JSON holds no launcher, and the one written before reads with none

### Requirement: The terminal seam reads the process an agent's program runs in

The terminal seam SHALL give the process the terminal reads running an agent's program, by its id; that nothing runs it, where the agent's part holds no such process or is gone; or unknown, in the terminal's words. A terminal that reads no process SHALL answer unknown, saying so: the seam's default (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A terminal that keeps the seam's default reads no process

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_reads_no_process` asks a terminal that answers only the seam's required operations for the process of an agent
- **THEN** it answers unknown, saying the terminal reads no process

#### Scenario: The process's answers in JSON

- **WHEN** the unit test `a_programs_process_reads_back` writes and reads a process read running as 41, nothing running, and unknown with words
- **THEN** each reads back unchanged

### Requirement: A start begun in another process says so

How a start began otherwise SHALL carry whether its program runs in another process than the one its start's launcher became: false by default, left out of the JSON while false, and false in a word written before. Its words SHALL say so, naming no process's id (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: Begun in another process

- **WHEN** the unit test `a_start_begun_in_another_process_says_so` writes and reads a start begun in another process, and reads its words
- **THEN** it reads back unchanged, and its words say it began in another process than the one its start's launcher became

#### Scenario: A word written before

- **WHEN** the same test reads a word of how a start began otherwise, written before, with no field for the process
- **THEN** it reads with the process false, and writes back with no such field

### Requirement: The terminal seam sends and watches the turn

The terminal seam SHALL send text to an agent as its send does, its held input cleared first, and answer that it saw the turn the sending began, the agent working or asking, within a bound it is given; that it saw none, with its words; or a refusal. A terminal that reads no turn SHALL refuse it, saying so, with nothing typed: the seam's default (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A terminal that keeps the seam's default reads no turn

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_reads_no_turn` asks a terminal that answers only the seam's required operations to send `go` to an agent and watch its turn
- **THEN** it refuses, saying it reads no turn a sending began

#### Scenario: A watched send's answers in JSON

- **WHEN** the unit test `a_watched_sends_answers_read_back` writes and reads a turn seen, a turn not seen with words, and a refusal with words
- **THEN** each reads back unchanged

### Requirement: A start holds when settles read its agent waiting

A start's held record SHALL carry when a settle first read its agent waiting and when one last did; none while none has, or once a settle read it otherwise. It SHALL be left out of the JSON while none, and be none in a start written before (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start read waiting

- **WHEN** the unit test `a_start_read_waiting_reads_back` writes and reads a start whose agent a settle first read waiting at 100 and last at 160
- **THEN** it reads back unchanged with both times

#### Scenario: A start written before

- **WHEN** the same test reads a start written before, with no field for its agent's waiting
- **THEN** it reads with none, and writes back with no such field

### Requirement: The store writes a file of a place's own folder once

The store seam SHALL write a file under a place's own folder only where none stands, whole, and SHALL give the text that stands where one does, writing nothing. A path outside the folder SHALL be refused (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`, `every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A file written once

- **WHEN** the store scenario "a file of a place's folder is written once" writes a file under a place's folder once, writes it again with other text, and writes a path outside the folder
- **THEN** the first writes it; the second writes nothing and gives the first text, which a read gives back; and the third is refused
