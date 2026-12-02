## MODIFIED Requirements

### Requirement: Every command answers from the one core

The binary SHALL offer `launch`, `status`, `list`, `prompt`, `message`, `hibernate`, `resume`, `stop`, `retry`, `finish`, `drop`, `done`, `tidy`, `settle`, `needs`, `priority` and `open`, each asking flume host, which answers from the one core over the host's profiles. Each SHALL print the answer for a person, or as its JSON with `--json`, and SHALL exit non-zero on a refusal. No command SHALL compute a stage's end, a status, a submission or a tidy of its own (56 to 61).

#### Scenario: The same answer through the command line and the core

- **WHEN** `flume status <place> --json` runs over a scratch repository and the core is asked the same in a test over the same state
- **THEN** the two answers are equal (S14, 60)

#### Scenario: A refusal

- **WHEN** `flume done` names a fix place
- **THEN** the JSON is a refusal naming the place and the exit is non-zero (S26, 61)

#### Scenario: The list through the command line and the core

- **WHEN** `flume list --json` runs over a scratch host and the core is asked the list in a test over the same state
- **THEN** the two answers are equal (60, 200)

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket for flume's store and print its document: the store's id, and each place that its tables hold with its state and its events in the order committed. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` runs, and `flume store --json` is asked
- **THEN** the answer names the store `flume_local` and holds the place under the `store_id` that `flume status --json` gives it, its first event its launch's request

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

### Requirement: flume host answers a store ask

flume host's socket SHALL take `{"ask":"store"}`, answer one `{"document": ...}` line with the store's id and its places, each with its state and its events, and close the connection. flume host SHALL refuse to run where its store does not open, naming the store's folder (`flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A store that is not open

- **WHEN** `flume host` starts while another process holds its store's folder
- **THEN** it is refused, naming the store's folder, and serves no socket

## ADDED Requirements

### Requirement: flume host takes each command's act on its socket

flume host's socket SHALL take `{"ask":"act"}` with a command's act as the command line parsed it, the request's id, the folder the command ran in and the variables the command reads. It SHALL answer one `{"document": <answer>}` line once the act's answer stands, where the act awaits a side effect it began once that effect is concluded and what follows it ran, and close the connection (`each-command-of-flume-asks-flume-host`).

#### Scenario: A retry through the socket

- **WHEN** a lost stage's `flume retry` runs on a scratch host whose `flume host` runs
- **THEN** flume host answers the core's answer, the command prints it, and the store holds the retry's request

### Requirement: An agent's hooks run beside its place's task

flume host SHALL run an act that decides a place's events in the place's task, and a read, a wait, an agent's ack and each hook of an agent but the deliver part's take beside every task, waking the place's task after an ack or a hook, so no hook waits behind its place's task (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A message while the agent's hooks go over the socket

- **WHEN** `flume message` asks flume host to hand words to an agent of the Claude Code profile, whose hooks ask flume host while the words are handed
- **THEN** each hook is answered while the message's hand runs, and the message is answered once the agent took the words

### Requirement: A command refuses where no flume host answers

A command that reads or acts on a place SHALL be refused where no `flume host` answers on its socket, naming the socket and the host's service manager. It SHALL commit nothing, act on nothing and start no process (`each-command-of-flume-asks-flume-host`, `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`).

#### Scenario: A launch with no flume host

- **WHEN** `flume launch` runs where nothing answers on flume host's socket
- **THEN** it is refused naming the socket and the service manager, no worktree or branch is made, and no store's folder is made

### Requirement: A hook goes on where no flume host answers

A hook of flume's plugins that asks flume host, such as `flume hook`, `flume started` or `flume settle --on-quiet`, SHALL exit 0 where no `flume host` answers, SHALL say on its error stream that flume host did not answer, and SHALL commit nothing (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A start hook with no flume host

- **WHEN** `flume started` runs in a place's agent where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names flume host, and no store's folder is made
