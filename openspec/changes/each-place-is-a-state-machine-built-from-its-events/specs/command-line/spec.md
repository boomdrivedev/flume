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

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket for flume's store and print its document: the store's id, and each place that its tables hold with its state and its events in the order committed. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL start one on a bare install and then ask it, and SHALL be refused, naming the socket and the host's service manager, where the host's settings say that the service manager keeps flume host (`reads-go-through-the-resident`, `the-service-manager-starts-each-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` runs, and `flume store --json` is asked
- **THEN** the answer names the store `flume_local` and holds the place under the `store_id` that `flume status --json` gives it, its first event its launch's request

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket, and the host's settings say `[host] managed = true`
- **THEN** it is refused, its words naming the socket and the service manager, and no store's folder is made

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

### Requirement: A command refuses where the service manager keeps flume host

A command that reads or acts on a place SHALL ask `flume host` on its socket. Where none answers and the host's settings say `[host] managed = true`, the command SHALL be refused, naming the socket and the service manager, and SHALL commit nothing, act on nothing and start no process (`each-command-of-flume-asks-flume-host`, `the-service-manager-starts-each-resident`).

#### Scenario: A launch where the service manager keeps flume host

- **WHEN** `flume launch` runs where nothing answers on flume host's socket, and the host's settings say `[host] managed = true`
- **THEN** it is refused naming the socket and the service manager, with the exit that `flume status` gives for the same refusal, no worktree or branch is made, no store's folder is made, and no flume host is started

### Requirement: A command starts flume host on a bare install

Where no `flume host` answers and the host's settings do not say `[host] managed = true`, a command that reads or acts on a place SHALL start its own executable's `flume host` under `host.start.lock` in flume's state folder, so two commands at once start one, SHALL wait at most 30 seconds for it to answer, and SHALL then ask it (`the-service-manager-starts-each-resident`, `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`).

#### Scenario: The first command on a bare install

- **WHEN** `flume status` runs where nothing answers on flume host's socket, and the host's settings say nothing of `managed`
- **THEN** it starts `flume host`, which answers its status, and the next command is answered by the same flume host

#### Scenario: Two commands at once on a bare install

- **WHEN** two `flume status` commands run at once where nothing answers on flume host's socket, on a bare install
- **THEN** each is answered by the one flume host that the first to take the start lock started

### Requirement: A flume host that a command starts is the host's own

A `flume host` that a command starts SHALL run in a process group of its own, working in `/`, reading nothing, with the host's own environment and none of the caller's place, its output in `host.log` in flume's state folder and the previous start's kept as `host.log.1`. Where it ends at its start, or does not answer within 30 seconds, the command SHALL be refused, naming that log.

#### Scenario: A flume host that ends at its start

- **WHEN** a command on a bare install starts `flume host`, and flume host ends at its start since another process holds its store's folder
- **THEN** the command is refused, its words naming `host.log` and what flume host said

### Requirement: A hook goes on where no flume host answers

A hook of flume's plugins that asks flume host, such as `flume hook`, `flume started` or `flume settle --on-quiet`, SHALL exit 0 where no `flume host` answers, SHALL say on its error stream that flume host did not answer, and SHALL commit nothing and start no flume host (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A start hook with no flume host

- **WHEN** `flume started` runs in a place's agent where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names flume host, and no store's folder is made
