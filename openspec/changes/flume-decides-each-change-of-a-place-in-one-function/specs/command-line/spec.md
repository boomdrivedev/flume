# Spec Delta

## ADDED Requirements

### Requirement: A hook leaves its message whether or not flume host answers

A hook of flume's plugin that has something to say, and the wrapper of a command's run, SHALL write it as a message in the place's folder whether or not a `flume host` answers. It SHALL find the folder by the file that `FLUME_RECORD` names, and SHALL write only where that file is its own start's (`each-command-of-flume-asks-flume-host`).

#### Scenario: Each message with no flume host

- **WHEN** the test `a_hook_leaves_its_message_with_no_flume_host` runs each hook that has something to say, and the wrapper as its command exits with 3, where nothing answers on flume host's socket
- **THEN** each leaves one message in the place's folder that only the host's user can read, the hooks exit 0 naming the socket on their error stream, and the wrapper exits with 3

#### Scenario: Another start's file

- **WHEN** the same test runs a hook whose secret is not that of the file that `FLUME_RECORD` names
- **THEN** it writes nothing and exits 0

### Requirement: No command takes a hold

Flume SHALL have no command, option, tool or move that puts work on hold (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Each old spelling
- **WHEN** the test `no_command_takes_a_hold` runs `flume hold`, `flume launch` with `--hold` and with `--hold-submission`, and the MCP tool `launch` with `hold` and with `hold_submission`
- **THEN** each is refused as unknown, and no fake records a call

### Requirement: A command names a place by its location or by its kind and name

A command SHALL name a place by its location or by `<kind>--<name>` of the repository it runs in, the repository being the directory holding a bare repository and its worktrees, or the main worktree; a place named by `<kind>--<name>` SHALL be the one at the location the place profile gives it, or, where the host's store holds none there and holds one at `<repository>/places/<kind>--<name>`, as an earlier flume made it, that one (C.1; record 0027).

#### Scenario: Recipients at the launch

- **WHEN** `flume launch` runs with `--recipient madswan/planner` and then with neither, `FLUME_RECIPIENT` set
- **THEN** the first place's recipient is `madswan/planner`, and the second's recipient is the variable's (7)

#### Scenario: Agent settings at the launch

- **WHEN** `flume launch --kind change --agent model=opus --agent verify.model=sonnet` runs, and then with `--agent env.A=1`
- **THEN** the first's construct and code start with `opus` and verify with `sonnet`, each at the `launch` layer, and the second is refused naming `env` as no setting `--agent` gives (7, 32)

#### Scenario: A place named from inside it

- **WHEN** `flume status fix--one --json` runs inside the place `fix--one` of a clone, and `flume status ./fix--one --json` in the directory holding it
- **THEN** each answers that place's status

#### Scenario: Every place under flume's data directory

- **WHEN** `flume launch --kind fix --name one` runs in a clone, and in the main worktree of a bare repository beside its worktrees
- **THEN** each place is under `$XDG_DATA_HOME/flume/places/<id>/`, the two at two locations, nothing in either repository's directory and neither's status showing one, and `flume status fix--one` in the main worktree and in the place answers the bare repository's

#### Scenario: A place made in the repository's directory, named by its kind and name

- **WHEN** a place stands at `<repository>/places/fix--one`, as an earlier flume made it inside a clone's main worktree or beside a bare repository's worktrees, and `flume status fix--one`, `flume launch --kind fix --name one`, `flume drop fix--one` and `flume tidy` run in the repository
- **THEN** status answers that place, the launch is refused naming `fix/one` and makes nothing, and the drop and the tidy remove its worktree and its branch, nothing moved under flume's data directory

### Requirement: needs --to, retry --answers and message --answers

The command line SHALL take `flume needs [--found] --to <role or address> "<words>"`, `flume retry <place> --answers <key>` and `flume message <place> --answers <key> "<words>"`, each answering from the one core in the JSON form and the person's, and each key as the inbox and status give it (41, 42, 49, 53, 61, 130).

#### Scenario: The forms

- **WHEN** `flume retry change--x --stage construct --answers stage/construct/1/ended-short --words "yes" --json` runs against the fakes
- **THEN** it answers in the JSON form with the place's status

#### Scenario: A stop-short addressed by its role

- **WHEN** a stage's agent of a place in `east` runs `flume needs --to ops "which queue's settings are live?"` against the fakes, with `ops` in its list
- **THEN** the stop-short is taken naming `east/ops`, and its answer says so

#### Scenario: A stop-short addressed to another stream

- **WHEN** the same agent runs `flume needs --to west/ops "which queue's settings are live?"`, with `west/ops` in its list
- **THEN** the stop-short is taken naming `west/ops`, and its answer says so

#### Scenario: A tell's key

- **WHEN** `flume tell change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form as `flume message` does, the words delivered as the answer to that stop-short

#### Scenario: A message's key

- **WHEN** `flume message change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form, its `act` `message`, the message delivered as the answer to that stop-short

#### Scenario: A key in a wrong form

- **WHEN** `flume retry change--x --answers construct` runs
- **THEN** it is refused naming the forms a key takes, and no agent is ended

### Requirement: A launch takes the id that its caller gives

`flume launch --id <id>` SHALL give the launch its caller's id, 1 to 64 letters, digits, `_` or `-`, and SHALL refuse any other, naming the form. The answer SHALL say where the launch was made before, with its place (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: An id the store cannot hold

- **WHEN** the engine scenario `an_id_the_store_cannot_hold_is_refused` launches with an id of another form
- **THEN** the launch is refused naming the form, and nothing is made

### Requirement: A commit ask commits what no queue decides, in one batch

flume host's socket SHALL take `{"ask":"commit","drive":<id>,"events":[...]}`, whose `drive` its form requires, each event as `{"name": "v<N>.<Name>", "args": {...}}` of a version flume's store's schema holds, commit them through that drive's store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` naming `local` of flume host's socket with this host's answer of a control that the store holds asked, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the answer once

### Requirement: A commit ask that holds a place's event, or that the store refuses, commits nothing

Where the drive's store refuses a commit ask's events, or is not open, flume host's socket SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`). So SHALL it for an ask that holds an event of a place other than a member's `MoveMade`, since the place's queue alone writes them (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: An event of a place

- **WHEN** the unit test `a_commit_ask_takes_no_event_that_a_places_queue_writes` asks `commit` naming `local` with a message's delivery and a place's `PlaceLaunched`
- **THEN** the answer is one `error` line naming the place, and the store is asked for no commit

## MODIFIED Requirements

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that finds no `flume host` on its socket SHALL do nothing but leave its message in the place's folder, where it has one. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A stop with no flume host

- **WHEN** the end-to-end test `with_no_flume_host_the_stop_leaves_no_process` runs `flume hook stop` in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, it leaves no process, and the place's state is as it was

### Requirement: list needs no repository and runs no tool

`flume list` SHALL take no argument but `--all`, need no repository and ask the core's list, of every place where `--all` is given and otherwise leaving out a place that landed or was dropped, settling nothing first, running no tool but each stream's terminal's runs, writing nothing and exiting 0 (57, 63, 200; core.52).

#### Scenario: A fix under the printed command, outside any repository

- **WHEN** a fix named one is launched over a scratch repository under the printed command, its code agent not yet said started, and `flume list` then runs outside any repository with `PATH` set to an empty scratch folder
- **THEN** it exits 0 having printed the fix's line, and writes nothing (57, 200, 201)

#### Scenario: Fifty places within a second

- **WHEN** a scratch host holds fifty places in three repositories and `flume list --json` runs
- **THEN** it answers fifty places' lines within a second of its start and exits 0 (200, S108)

#### Scenario: A dropped place listed only with --all

- **WHEN** a scratch host holds the fix named one, launched under the printed command, and the fix named gone, dropped, and `flume list --json` and then `flume list --all --json` run outside any repository
- **THEN** the first gives `fix--one · code · starting` alone, the second `fix--gone · dropped` and then `fix--one · code · starting`, and each exits 0 (63, 200)

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, open each store that its drives name, answer one `{"document": {"stores": [...], "closed": [...]}}` line, each open store with its id, its drive and its places, in order of its drive's id, and each store that is not open with its id, its drive and why, and close the connection. A store that is not open SHALL hold back no other store's places (`reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A read

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and the empty store of one attached drive
- **THEN** it reads one document line with both stores in order of their drives' ids, the place in the store of `local`, and the connection closes

#### Scenario: A store that is not open

- **WHEN** `read` is asked of flume host's lead while a store does not open
- **THEN** the answer is the stores' document, which names the store that is not open and why

### Requirement: Every process reaches flume's store through flume host

Each process of flume's but flume host SHALL read a place's launch and end through flume host's `place`, `places`, `places-of` and `unanswered` asks, and commit a message through its `commit` ask, each naming the place's drive. flume host SHALL read and commit through the open store of that drive, and while that store is not open, its reads and commits SHALL be refused, naming why.

#### Scenario: A launch and a drop through flume host

- **WHEN** the end-to-end test `a_place_launches_and_ends_from_its_own_events` launches a place on a scratch host whose flume host the kit serves, drops it, and asks `flume store --json`
- **THEN** the store `flume_local` gives the place with its launch's name, kind, branch and base and its end `dropped`, and no file of the place's state stood

## REMOVED Requirements

### Requirement: flume host commits a commit ask's events in one batch

**Reason**: The ask took any event of a place beside the place's queue.

**Migration**: The requirement "A commit ask commits what no queue decides, in one batch" says what it takes.

### Requirement: flume host commits nothing of a commit ask its store refuses

**Reason**: The ask took any event of a place beside the place's queue.

**Migration**: Its text stands in the requirement "A commit ask that holds a place's event, or that the store refuses, commits nothing".

### Requirement: A place named by its location or its kind and name

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A command names a place by its location or by its kind and name".

### Requirement: needs --to, hold --waiting, retry --answers and message --answers

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "needs --to, retry --answers and message --answers".
