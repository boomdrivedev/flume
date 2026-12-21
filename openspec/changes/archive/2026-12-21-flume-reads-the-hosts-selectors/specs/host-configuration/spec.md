## MODIFIED Requirements

### Requirement: The local layer sets only C.7's keys

The local layer SHALL set only a stream's `agents`, `priority`,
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

- **WHEN** the local layer is not TOML, or gives `[streams.work] agents = "three"`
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

### Requirement: The managed layer pins keys

The managed layer SHALL pin keys by `pin` under `[host]`, a list of
dotted keys in TOML's spelling, each naming a key the local layer may
set or a table holding some; a local key a pin holds SHALL be passed
over, status naming it with its pin, and the rest taken; a pin naming
nothing the local layer may set SHALL refuse the configuration naming
the pin, as any fault of the managed layer does (C.7).

#### Scenario: One key pinned

- **WHEN** the managed layer gives `work` six agents and pins `"streams.work.agents"`, and the local layer gives `work` three agents and a priority of 30
- **THEN** the local priority is taken, its agents are passed over, `work` reads six agents from the managed layer, and status names `streams.work.agents` with its pin (C.7, S83)

#### Scenario: A table pinned

- **WHEN** the managed layer pins `"streams.work"`, and the local layer gives `work` three agents and the session `office`, and a selector of `match = { kind = "fix" }` with `stream = "work"`
- **THEN** both of work's keys are passed over and the fix's stream is taken (C.7)

#### Scenario: A pin of nothing the local layer sets

- **WHEN** the managed layer pins `"pools.work"`
- **THEN** reading the configuration is refused naming the pin (C.7)

### Requirement: A repository's tables are named by its address, else its folder

The host's configuration SHALL name a repository, in
`[repos."<repository>"]` and every table under it, by its address,
`<owner>/<name>` as its clone's `origin` gives it on its forge, and by
its folder, a leading `~` in the key the home, where its clone has no
forge origin. A key SHALL be matched exactly, with no star (143, 180,
C.7; record 0055).

#### Scenario: The address's table

- **WHEN** the managed layer gives `[repos."acme/acme".kinds.fix.agents] model = "haiku"` and `[repos."acme/acme".agents] keep_open = "2h"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take the model `haiku` and `keep_open` `2h`, each from `host-repository` (32, 143)

#### Scenario: A repository with no address

- **WHEN** the managed layer gives `[repos."/r".agents] keep_open = "1h"` and `[repos."acme/acme".agents] keep_open = "2h"`, and the repository at `/r` has no address
- **THEN** a fix's agents in `/r` take `keep_open` `1h`, from `host-repository` (143)

#### Scenario: Matched exactly

- **WHEN** the managed layer gives `[repos."Acme/acme".agents] keep_open = "1h"` and `[repos."acme/*".agents] keep_open = "2h"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take neither table's `keep_open` (143)

### Requirement: The address's table stands whole, else the folder's

Where the configuration has a table under a repository's address, that
table SHALL be the repository's, whole, and its folder's SHALL not be
read; otherwise its folder's SHALL be, so a file written by folder
reads as it did (143; record 0055).

#### Scenario: A folder's table where no table names the address

- **WHEN** the managed layer gives `[repos."~/Code/acme".agents] keep_open = "1h"` and no table under `acme/acme`, and the repository in `~/Code/acme` has the address `acme/acme`
- **THEN** a fix's agents in it take `keep_open` `1h`, from `host-repository`, so a file written by folder reads as it did (143; record 0055)

#### Scenario: The address's table whole over the folder's

- **WHEN** the managed layer gives `[repos."acme/acme".agents] keep_open = "2h"` and `[repos."/r".kinds.fix.agents] model = "haiku"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix's agents in `/r` take `keep_open` `2h` from `host-repository` and not `haiku`, the folder's table not read (143)

### Requirement: The local layer finds an address's table by its key

The local layer SHALL set a key of a managed table named by an address
under the same key, and a selector's key by the same match, and a pin
SHALL name such a key as it names any other (C.7; core.45).

#### Scenario: An address's stream set locally

- **WHEN** the managed layer gives a selector of `match = { repository = "acme/acme" }` with `stream = "work"` and the local layer gives one of the same match with `stream = "personal"`, and then the managed layer also gives `[host] pin = ["selectors"]`
- **THEN** the host gives the repository whose address is `acme/acme` `personal` from the local layer, and with the pin `work` from the managed layer, status naming the selector `{ repository = "acme/acme" }` passed over (C.7; core.45)

#### Scenario: An address's setting set locally

- **WHEN** the managed layer gives `[repos."acme/acme".agents] keep_open = "2h"` and the local layer gives `[repos."acme/acme".agents] keep_open = "30m"`, and then the managed layer also gives `[host] pin = ["repos.\"acme/acme\".agents.keep_open"]`
- **THEN** a fix's agents in the repository whose address is `acme/acme` take `30m` from the local layer, and with the pin `2h` from the managed layer, status naming the key passed over (C.7; core.45)
