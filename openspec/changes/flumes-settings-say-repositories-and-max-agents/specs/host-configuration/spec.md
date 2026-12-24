# Spec Delta

## ADDED Requirements

### Requirement: A key flume does not know is refused

flume SHALL refuse the managed layer where any table of it holds a key
that flume does not know, and a local layer that holds one SHALL not be
taken. The words SHALL name the file, the table and the key, and the
closest key that the table takes, or each key it takes where none is
close. A name that the writer chooses SHALL be no such key
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: An unknown key in each table

- **WHEN** the unit test `known_keys_an_unknown_key_in_each_table` reads a managed layer giving, one at a time, `[hosts] max_agents = 4`, `[host] max_agnts = 4`, `[streams.work] priorty = 1`, `[streams.work.labels.operation] pool = "ops"`, `[streams.work.kinds.research] label = "inception"`, `[streams.work.kinds.release.stages.review] pool = "work"`, `[pools.work] treshold = 80`, `[kinds.fix] agent = {}`, `[repositories."acme/web"] kind = {}` and `[agents] keep_opn = "1h"`
- **THEN** each is refused naming the table and the key, and `host`, `max_agents`, `priority`, `threshold`, `agents`, `kinds` and `keep_open` as the closest where the key is close to one

#### Scenario: Each key flume knows

- **WHEN** the unit test `known_keys_each_known_key_is_taken` reads `nix/tests/files/every-key.toml`
- **THEN** the file is read, with no key refused

### Requirement: What an agent program reads is not judged

flume SHALL refuse no key inside a program's `settings` in an agents
table, since that program reads them, nor inside an account's `env` or
`[telemetry.attributes]`, whose names the writer chooses
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A program's own settings

- **WHEN** the unit test `known_keys_a_programs_settings_are_its_own` reads `[agents.programs.claude.settings]` giving `repos = 3`, `agents = "x"` and `keep_open = "0"`
- **THEN** the file is read, and the settings hold the three as written

### Requirement: A refusal gives no value but a length of time

The words that refuse an unknown key, an old key or a length of time
with no unit SHALL give the value of a length of time alone, and of no
other key, since a file can hold a secret. They MAY name a selector by
its match, and SHALL give a stream or a label in the selector to write.

#### Scenario: A key beside a program's settings

- **WHEN** the unit test `known_keys_a_refusal_gives_no_other_value` reads `[agents]` with `keep_open = "90"`, `[agents.programs.claude]` with `token = "s3cret-1"`, and `[agents.programs.claude.settings]` with `apiKey = "s3cret-2"` and `keep_open = "0"`
- **THEN** the refusal names `agents.programs.claude`'s `token` and gives `"90s"` to write for `"90"`, and holds neither secret nor any key of the program's settings

### Requirement: An old key is refused naming the new one

flume SHALL refuse `repos`, and `agents` where it is a count of agents
in `[host]`, a stream or an account, and `[host] terminal`. The words
SHALL name `repositories`, `max_agents` and `multiplexer` as what to
write in its place. A
`[host] pin` SHALL be refused the same way where it names a key by its
old name. No old key SHALL be read as its new one
(`settings-keys-that-mislead-take-a-plainer-name`,
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: Each old key

- **WHEN** the unit test `known_keys_an_old_key_names_the_new_one` reads, one at a time, `[repos."acme/web".agents] model = "opus"`, `[host] agents = 4`, `[streams.work] agents = 3`, an account of `[pools.work]` with `agents = 2`, and `[host] pin = ["streams.work.agents"]`
- **THEN** each is refused naming the key and what to write: `repositories."acme/web"`, `host.max_agents`, `streams.work.max_agents`, the account's `max_agents`, and the pin `streams.work.max_agents`

#### Scenario: The older name of the multiplexer

- **WHEN** the unit test `known_keys_the_hosts_terminal_is_multiplexer` reads `[host] terminal = "herdr"`, and then the same beside `multiplexer = "printed"`
- **THEN** each is refused as `[host] terminal is now multiplexer`, and `[host] terminal_app = "ghostty"` is read

### Requirement: A refusal gives every key to change at once

Where a layer holds more than one key that flume does not know, old
key or length of time with no unit, flume SHALL name each of them in
one refusal, on one line, in the file's order of tables, each with what
to write in its place. The `fault` that status gives for a local layer
SHALL do the same.

#### Scenario: A file of old keys

- **WHEN** the unit test `known_keys_every_fault_at_once` reads a managed layer giving `[host]` `agents = 6` and `ends_expire = "0"`, `[streams.work] agents = 3`, `[repos."acme/web"] stream = "work"`, and `[kinds.fix]` `label = "operation"` and `modle = "opus"`
- **THEN** one refusal names all six, with the selector to write for the stream and for the label

#### Scenario: The old layout over the command line

- **WHEN** the test `a_file_of_old_keys_is_refused_whole` runs `flume status` on a scratch host whose managed file gives `[host] agents = 6` and `[repos."acme/web".agents] model = "opus"`
- **THEN** its words name the file, `host.max_agents` and `repositories."acme/web"`

### Requirement: A length of time in the host's files has a unit

Each length of time in the host's configuration and in a roles file
SHALL be a whole number and one unit, `s`, `m`, `h`, `d` or `w`. flume
SHALL refuse any other form, naming the key. The words SHALL give the
value to write where a bare number was given, `"0s"` for `"0"`
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Each form

- **WHEN** the unit test `known_keys_a_time_has_a_unit` reads `[agents] keep_open` as `"90s"`, `"90m"`, `"2h"`, `"2d"`, `"1w"` and `"0s"`, and then as `"0"`, `"90"`, `"1h30m"`, `"1.5h"` and `90`
- **THEN** the first six are read, and each of the others is refused naming `agents.keep_open`, with `"0s"` to write for `"0"` and `"90s"` for `"90"` and `90`

#### Scenario: A time kept from its start

- **WHEN** the unit test `a_kept_time_reads_in_either_form` reads a start's kept `keep_open` of `2d`, and one of `90` that a launch gave
- **THEN** the first is 172800 seconds and the second 90

#### Scenario: A place of an older flume

- **WHEN** the test `an_older_places_kept_times_still_read` reads a stored start whose `keep_open` is `"0"`, and one whose `keep_open` is `"90"`, and the test `a_stored_document_with_unknown_still_reads` a place's document that holds a key `unknown`
- **THEN** the first is kept open for no time, the second for 90 seconds, and the document reads

## MODIFIED Requirements

### Requirement: The local layer sets only C.7's keys

The local layer SHALL set only a stream's `max_agents`, `priority`,
`points`, `pace`, `session` and `multiplexer`, the `session` a stream
names for a kind and for a kind's stage, a label's `owed` and
`reserved`, each selector's `stream` and `label`, and a kind's agents
table; a local file setting any other key, unreadable, or setting a
value its key refuses, SHALL not be taken at all, the managed layer read
alone (C.7, 199).

#### Scenario: A local file that sets a pool

- **WHEN** the local layer of a host whose managed layer gives `work` six agents gives it three, and also gives `[pools.work]` a strategy and an account
- **THEN** no key of it is taken, `work` reads six agents from the managed layer, and status names `pools.work` (C.7, S83)

#### Scenario: A stream's pool set locally

- **WHEN** the local layer gives `[streams.work] pool = "personal"`
- **THEN** no key of it is taken, and status names `streams.work.pool` (C.7)

#### Scenario: A local file at fault

- **WHEN** the local layer is not TOML, or gives `[streams.work] max_agents = "three"`
- **THEN** no key of it is taken, status gives its fault, and every command runs on the managed layer alone (C.7)

#### Scenario: A stream only the local layer names

- **WHEN** the local layer gives `[streams.nightly]` one agent and a selector of `match = { kind = "chore" }` with `stream = "nightly"`, and the managed layer gives `[host] pool = "personal"`
- **THEN** the host declares `nightly` with one agent from the local layer and the pool `personal` from the host's, and a chore runs in it (143, C.7)

#### Scenario: A stream's multiplexer set locally

- **WHEN** the managed layer gives `[host] multiplexer = "herdr"` and `[streams.trial] multiplexer = "printed"`, and the local layer gives `[streams.trial] multiplexer = "herdr"`
- **THEN** the local layer is taken, `trial` reads `herdr` from `stream` in the local layer, and status gives it with that layer (190, C.7, S91)

#### Scenario: A kind's session and a stage's set locally

- **WHEN** the managed layer gives `[streams.work.kinds.research] session = "work-design"`, and the local layer gives it `session = "work-research"` and `[streams.work.kinds.release.stages.review] session = "work-review"`
- **THEN** the local layer is taken, research reads `work-research` and release's review `work-review` in `work`, each from the local layer, and status gives each with that layer (199, C.7, S107)

#### Scenario: A kind's table key the local layer cannot set

- **WHEN** the local layer gives `[streams.work.kinds.research] label = "inception"`
- **THEN** no key of it is taken, and status names `streams.work.kinds.research.label` (C.7)

#### Scenario: A kind's session pinned

- **WHEN** the managed layer gives `[streams.work.kinds.research] session = "work-design"` and pins `"streams.work.kinds"`, and the local layer gives research `session = "work-research"` and `work` three agents
- **THEN** `work`'s three agents are taken, research's session is passed over and reads `work-design` from the managed layer, and status names `streams.work.kinds.research.session` with its pin (199, C.7)

#### Scenario: A label's share set locally

- **WHEN** the local layer gives `streams.work.labels.operation.owed = 3` and `streams.work.labels.operation.reserved = 1`
- **THEN** the local layer is taken, `operation` is owed three in `work` and holds one reserved, each from the local layer (181, C.7, S85)

#### Scenario: A label's old key set locally

- **WHEN** the local layer gives `streams.work.labels.operation.reserve = 3`
- **THEN** no key of it is taken, and status names `streams.work.labels.operation.reserve` (181, C.7)

#### Scenario: A key flume does not know set locally

- **WHEN** the unit test `known_keys_an_unknown_key_leaves_the_local_layer` reads a local layer giving `[kinds.change.agents] modle = "opus"` and `[streams.work] max_agents = 3`, over a managed layer that gives `work` six
- **THEN** no key of it is taken, `work` reads six, and status names `kinds.change.agents.modle` and `model` as the closest

### Requirement: The managed layer pins keys

The managed layer SHALL pin keys by `pin` under `[host]`, a list of
dotted keys in TOML's spelling, each naming a key the local layer may
set or a table holding some; a local key a pin holds SHALL be passed
over, status naming it with its pin, and the rest taken; a pin naming
nothing the local layer may set SHALL refuse the configuration naming
the pin, as any fault of the managed layer does (C.7).

#### Scenario: One key pinned

- **WHEN** the managed layer gives `work` six agents and pins `"streams.work.max_agents"`, and the local layer gives `work` three agents and a priority of 30
- **THEN** the local priority is taken, its agents are passed over, `work` reads six agents from the managed layer, and status names `streams.work.max_agents` with its pin (C.7, S83)

#### Scenario: A table pinned

- **WHEN** the managed layer pins `"streams.work"`, and the local layer gives `work` three agents and the session `office`, and a selector of `match = { kind = "fix" }` with `stream = "work"`
- **THEN** both of work's keys are passed over and the fix's stream is taken (C.7)

#### Scenario: A pin of nothing the local layer sets

- **WHEN** the managed layer pins `"pools.work"`
- **THEN** reading the configuration is refused naming the pin (C.7)

### Requirement: Status gives every value with its layer

Status's JSON form SHALL give every value of the host's configuration
with the layer it came from, `managed` or `local`, an account's
variables by name and `<set>` and never a value; and both forms SHALL
give whether the local layer was taken, and where not, each key or the
fault, each value it set, and each key passed over with its pin (56,
C.7; core.30).

#### Scenario: Values from both layers

- **WHEN** status is asked of a host whose local layer gives `work` three agents and a priority of 30
- **THEN** its JSON form gives `streams.work.max_agents` 3 and `streams.work.priority` 30 from `local`, `streams.work.pool` from `managed`, and each account's variables by name and `<set>`, and the person's form gives the two local values (56, S83; core.30)

#### Scenario: A local layer not taken

- **WHEN** status is asked of a host whose local layer sets `[pools.work]`
- **THEN** both forms give the local layer not taken, naming `pools.work`, and the JSON form every value from `managed` (56, S83)

### Requirement: A repository's tables are named by its address, else its folder

The host's configuration SHALL name a repository, in
`[repositories."<repository>"]` and every table under it, by its address,
`<owner>/<name>` as its clone's `origin` gives it on its forge, and by
its folder, a leading `~` in the key the home, where its clone has no
forge origin. A key SHALL be matched exactly, with no star (143, 180,
C.7; record 0055).

#### Scenario: The address's table

- **WHEN** the managed layer gives `[repositories."acme/acme".kinds.fix.agents] model = "haiku"` and `[repositories."acme/acme".agents] keep_open = "2h"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take the model `haiku` and `keep_open` `2h`, each from `host-repository` (32, 143)

#### Scenario: A repository with no address

- **WHEN** the managed layer gives `[repositories."/r".agents] keep_open = "1h"` and `[repositories."acme/acme".agents] keep_open = "2h"`, and the repository at `/r` has no address
- **THEN** a fix's agents in `/r` take `keep_open` `1h`, from `host-repository` (143)

#### Scenario: Matched exactly

- **WHEN** the managed layer gives `[repositories."Acme/acme".agents] keep_open = "1h"` and `[repositories."acme/*".agents] keep_open = "2h"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take neither table's `keep_open` (143)

### Requirement: The address's table stands whole, else the folder's

Where the configuration has a table under a repository's address, that
table SHALL be the repository's, whole, and its folder's SHALL not be
read; otherwise its folder's SHALL be, so a file written by folder
reads as it did (143; record 0055).

#### Scenario: A folder's table where no table names the address

- **WHEN** the managed layer gives `[repositories."~/Code/acme".agents] keep_open = "1h"` and no table under `acme/acme`, and the repository in `~/Code/acme` has the address `acme/acme`
- **THEN** a fix's agents in it take `keep_open` `1h`, from `host-repository`, so a file written by folder reads as it did (143; record 0055)

#### Scenario: The address's table whole over the folder's

- **WHEN** the managed layer gives `[repositories."acme/acme".agents] keep_open = "2h"` and `[repositories."/r".kinds.fix.agents] model = "haiku"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take `keep_open` `2h` from `host-repository` and not `haiku`, the folder's table not read (143)

### Requirement: The local layer finds an address's table by its key

The local layer SHALL set a key of a managed table named by an address
under the same key, and a selector's key by the same match, and a pin
SHALL name such a key as it names any other (C.7; core.45).

#### Scenario: An address's stream set locally

- **WHEN** the managed layer gives a selector of `match = { repository = "acme/acme" }` with `stream = "work"` and the local layer gives one of the same match with `stream = "personal"`, and then the managed layer also gives `[host] pin = ["selectors"]`
- **THEN** the host gives the repository whose address is `acme/acme` `personal` from the local layer, and with the pin `work` from the managed layer, status naming the selector `{ repository = "acme/acme" }` passed over (C.7; core.45)

#### Scenario: An address's setting set locally

- **WHEN** the managed layer gives `[repositories."acme/acme".agents] keep_open = "2h"` and the local layer gives `[repositories."acme/acme".agents] keep_open = "30m"`, and then the managed layer also gives `[host] pin = ["repositories.\"acme/acme\".agents.keep_open"]`
- **THEN** a fix's agents in the repository whose address is `acme/acme` take `30m` from the local layer, and with the pin `2h` from the managed layer, status naming the key passed over (C.7; core.45)
