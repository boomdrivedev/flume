# host-configuration Specification

## Purpose
The host's configuration in two layers: the managed `config.toml` and
the local `config.local.toml` read over it key by key at each reading,
the local layer setting only C.7's keys and none the managed layer
pins, a local layer at fault not taken, flume writing neither file, and
status giving every value with its layer (32, C.7).

## Requirements

### Requirement: A managed layer and a local layer over it

The host's configuration SHALL be read from its managed layer,
`$XDG_CONFIG_HOME/flume/config.toml`, and its local layer,
`config.local.toml` beside it, at each reading, a key the local layer
sets replacing the managed layer's whole; a host with no local file
SHALL read the managed layer alone, and no command of flume's SHALL
write either file (32, C.7; core.16).

#### Scenario: A stream's bound and priority set locally

- **WHEN** the managed layer gives `[streams.work]` six agents and the pool `work`, and the local layer gives it three agents and a priority of 30
- **THEN** the host reads `work` at three agents and priority 30, each from the local layer, and its pool from the managed one, and the next start finds room for three (32, C.7, S83)

#### Scenario: A kind's settings key by key

- **WHEN** the managed layer gives `[kinds.change.agents]` the model `opus` and instructions, and the local layer gives it the model `sonnet`
- **THEN** a change's agents take `sonnet` from the local layer and the instructions from the managed one (32, C.7)

#### Scenario: No local file

- **WHEN** the host has no `config.local.toml`
- **THEN** it reads the managed layer alone, and status says the local layer has no file (C.7)

#### Scenario: flume writes neither file

- **WHEN** a launch, its settles, status and its tidy run on a host with both files
- **THEN** neither file's content or write time changes (C.7; core.16)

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

### Requirement: Status gives every value with its layer

Status's JSON form SHALL give every value of the host's configuration
with the layer it came from, `managed` or `local`, an account's
variables by name and `<set>` and never a value; and both forms SHALL
give whether the local layer was taken, and where not, each key or the
fault, each value it set, and each key passed over with its pin (56,
C.7; core.30).

#### Scenario: Values from both layers

- **WHEN** status is asked of a host whose local layer gives `work` three agents and a priority of 30
- **THEN** its JSON form gives `streams.work.agents` 3 and `streams.work.priority` 30 from `local`, `streams.work.pool` from `managed`, and each account's variables by name and `<set>`, and the person's form gives the two local values (56, S83; core.30)

#### Scenario: A local layer not taken

- **WHEN** status is asked of a host whose local layer sets `[pools.work]`
- **THEN** both forms give the local layer not taken, naming `pools.work`, and the JSON form every value from `managed` (56, S83)

### Requirement: A local layer left out is said until it is right

While the local layer is not taken, status SHALL say so before all else,
its JSON form as `left_out`, with the file and each fault's line, key and
what would be right, until the file is right. A command that runs by the
settings SHALL say it once on its error stream, and `flume host` once in
its log as it starts. None SHALL give a value that could be a secret
(C.7; `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: A local layer left out and then mended

- **WHEN** the local layer gives `[streams.work] agnets = 3` on its third line, status and a settle are asked, and the file is then written right and status asked again
- **THEN** the first status opens with the file, line 3, `streams.work.agnets` and the keys it may set there, the settle says the same once on its error stream, and the second status says nothing of it

#### Scenario: A secret in a local layer at fault

- **WHEN** a value shaped as a credential, or one of a program's own settings, stands where the local layer's fault lies
- **THEN** neither form gives it, the words giving `<set>` in its place

#### Scenario: A value that holds another

- **WHEN** the unit test `words_give_no_part_of_a_value_that_holds_another` gives two such values, one the start of the other, in each order
- **THEN** the words give `<set>` in place of each and no part of either

### Requirement: A stream's view, terminal app and title are the managed layer's

A stream's `view`, `terminal_app` and `title`, and every key of
`[host]`, SHALL be the managed layer's alone: a local file that sets one
SHALL not be taken at all, status naming the key, the managed layer read
alone (186, C.7).

#### Scenario: A stream's view set locally

- **WHEN** the local layer gives `[streams.work] view = "app"`
- **THEN** no key of it is taken, and status names `streams.work.view` (186, C.7)

#### Scenario: A stream's title or the host's multiplexer set locally

- **WHEN** the local layer gives `[streams.work] title = "Mine"`, or `[host] multiplexer = "herdr"`
- **THEN** no key of it is taken, and status names `streams.work.title`, or `host.multiplexer` (186, C.7)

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

### Requirement: The managed layer's telemetry table

The managed layer MAY give `[telemetry]`: `send`, a boolean, `false`
where unset; `collector`, the address flume sends to; `service`, a
non-empty string, `flume` where unset; `traces`, `metrics` and `logs`,
each a boolean, `true` where unset; and `[telemetry.attributes]`, each
a string. Status SHALL give each value with its layer (216, C.7).

#### Scenario: A table that sends

- **WHEN** the managed layer gives `[telemetry]` with `send = true`, `collector = "http://localhost:4318/"` and `traces = false`
- **THEN** the host reads telemetry sent to `http://localhost:4318` as the service `flume`, with metrics and logs and no traces, and status gives each value from `managed` (216, C.7)

### Requirement: A telemetry table that does not read is refused

A `[telemetry]` SHALL be refused naming the key, as any key of the
managed layer that does not read is, where it gives a key it does not
read, a value its key does not take, a `send` of `true` with no
collector, an attribute shaped as a credential, or a collector that is
not `http://`, a host of the loopback (`localhost`, an address of
`127.0.0.0/8` or `[::1]`), a port and at most a path (C.7; core.50,
core.56).

#### Scenario: A table that sends names its collector

- **WHEN** the managed layer gives `[telemetry] send = true` with no collector
- **THEN** the configuration is refused naming `[telemetry] collector` and `send = true` (C.7)

#### Scenario: A collector off the loopback

- **WHEN** the managed layer gives `[telemetry]` a collector of `https://localhost:4318`, `http://otel.example:4318`, `http://localhost` or `localhost:4318`
- **THEN** each is refused naming `[telemetry] collector` and what it lacks: plain HTTP, the host's loopback, or a port (C.7; core.56)

#### Scenario: A key telemetry does not read

- **WHEN** the managed layer gives `[telemetry] headers = "x"`, or an attribute `token` whose value is shaped as a credential
- **THEN** the configuration is refused naming `telemetry.headers`, and in the second `telemetry.attributes.token` and never its value (C.7; core.50)

### Requirement: The local layer sets no telemetry

A local layer that sets any key of `[telemetry]` SHALL not be taken,
as for any key outside C.7's list (C.7, 216; core.45).

#### Scenario: The local layer turns telemetry on

- **WHEN** the local layer gives `[telemetry] send = true`
- **THEN** no key of it is taken, status names `telemetry.send`, and nothing is sent (C.7, 216; core.45)

### Requirement: The managed layer names the root of the host's clones

The host's configuration SHALL read `[host] clones`, the folder that holds the host's one clone of each repository at `<clones>/<owner>/<name>/<name>.git`, an absolute path or a leading `~` the home, from the managed layer alone, none where it is not given, refusing any other form naming the key, and status SHALL give it with its layer (C.7; `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: A root named

- **WHEN** the unit test `the_hosts_clone_root_is_the_managed_layers` reads a managed layer that gives `[host] clones = "~/.local/share/boomdrive/repositories"`
- **THEN** the host reads the root under the home, and status gives it from the managed layer

#### Scenario: No root named

- **WHEN** the same test reads a managed layer that gives no `clones`
- **THEN** the host names no root, and has no clone of any repository

#### Scenario: A root refused

- **WHEN** the same test reads a managed layer that gives `[host] clones = "repositories"`, or `clones = 3`
- **THEN** the configuration is refused naming `host.clones`, as any `[host]` key out of its form is (C.7)

#### Scenario: A root in the local layer

- **WHEN** the same test reads a local layer that gives `[host] clones = "/elsewhere"` over a managed layer that gives none
- **THEN** the local layer is not taken, status naming the key, and the host names no root (C.7)

### Requirement: The managed layer names the host's fetcher

The host's configuration SHALL read `[host] fetcher`, the profile of the host's fetcher, `sluice` or `git`, from the managed layer alone, `git` where it is not given. A word that names no fetcher's profile SHALL be refused naming `host.fetcher` and the profiles, and status SHALL give it with its layer (C.7; `sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).

#### Scenario: The sluice fetcher named

- **WHEN** the unit test `the_hosts_fetcher_is_the_managed_layers` reads a managed layer that gives `[host] fetcher = "sluice"`
- **THEN** the host's fetcher is the sluice profile, and status gives `host.fetcher` from the managed layer

#### Scenario: No fetcher named

- **WHEN** the same test reads a managed layer that gives no `fetcher`
- **THEN** the host's fetcher is the git profile

#### Scenario: A fetcher refused

- **WHEN** the same test reads a managed layer that gives `[host] fetcher = "rsync"`, or `fetcher = 3`
- **THEN** the configuration is refused naming `host.fetcher`, the first naming `sluice` and `git`

#### Scenario: A fetcher in the local layer

- **WHEN** the same test reads a local layer that gives `[host] fetcher = "sluice"` over a managed layer that gives none
- **THEN** the local layer's key is not taken, status naming it, and the host's fetcher is the git profile (C.7)

### Requirement: The managed layer names the host's inbox

The host's configuration SHALL read `[host] inbox`, the profile of the host's inbox, `millpond`, from the managed layer alone, none where it is not given. A word that names no inbox's profile SHALL be refused naming `host.inbox` and the profiles, and status SHALL give it with its layer.

#### Scenario: The millpond inbox named

- **WHEN** the unit test `the_hosts_inbox_is_the_managed_layers` reads a managed layer that gives `[host] inbox = "millpond"`
- **THEN** the host's inbox is the millpond profile, and status gives `host.inbox` from the managed layer

#### Scenario: No inbox named

- **WHEN** the same test reads a managed layer that gives no `inbox`
- **THEN** the host names no inbox

#### Scenario: An inbox refused

- **WHEN** the same test reads a managed layer that gives `[host] inbox = "mailbox"`, or `inbox = 3`
- **THEN** the configuration is refused naming `host.inbox`, the first naming `millpond`

#### Scenario: An inbox in the local layer

- **WHEN** the same test reads a local layer that gives `[host] inbox = "millpond"` over a managed layer that gives none
- **THEN** the local layer's key is not taken, status naming it, and the host names no inbox (C.7)

### Requirement: The managed layer names the drives whose sources the host runs

The host's configuration SHALL read `[host] sources`, the ids of the drives whose sources this host runs, from the managed layer alone, none where it is not given. A value that is not a list of non-empty strings SHALL be refused naming `host.sources`. A `sources` that names a drive while no `inbox` is given SHALL be refused naming `host.inbox`. Status SHALL give it with its layer.

#### Scenario: Two drives named

- **WHEN** the unit test `the_drives_whose_sources_the_host_runs_are_the_managed_layers` reads a managed layer that gives `[host] inbox = "millpond"` and `sources = ["drv-a", "drv-b"]`
- **THEN** the host runs the sources of `drv-a` and `drv-b`, and status gives `host.sources` from the managed layer

#### Scenario: Sources refused

- **WHEN** the same test reads a managed layer that gives `sources = "drv-a"`, then `sources = [""]`, then `sources = ["drv-a"]` with no `inbox`
- **THEN** the first two are refused naming `host.sources`, and the third naming `host.inbox`

#### Scenario: Sources in the local layer

- **WHEN** the same test reads a local layer that gives `[host] sources = ["drv-a"]` over a managed layer that gives `inbox = "millpond"` and no `sources`
- **THEN** the local layer's key is not taken, status naming it, and the host runs the sources of no drive (C.7)

### Requirement: The managed layer names the root of the host's main checkouts

The host's configuration SHALL read `[host] main_checkouts`, the folder that holds each drive's main checkouts at `<main_checkouts>/<owner>/<name>` and their workspaces, an absolute path or a leading `~` the home, from the managed layer alone, none where it is not given, refusing any other form naming the key. Status SHALL give it with its layer (C.7; `flume-host-keeps-a-main-checkout-of-each-repository`).

#### Scenario: A root named

- **WHEN** the unit test `the_hosts_main_checkouts_root_is_the_managed_layers` reads a managed layer that gives `[host] main_checkouts = "~/Code"`
- **THEN** the host reads the root under the home, and status gives it from the managed layer

#### Scenario: No root named

- **WHEN** the same test reads a managed layer that gives no `main_checkouts`
- **THEN** the host names no root, and keeps no main checkout

#### Scenario: A root refused

- **WHEN** the same test reads a managed layer that gives `[host] main_checkouts = "Code"`, `"~other/Code"` or `3`
- **THEN** the configuration is refused naming `host.main_checkouts`, as any `[host]` key out of its form is (C.7)

#### Scenario: A root in the local layer

- **WHEN** the same test reads a local layer that gives `[host] main_checkouts = "/elsewhere"` over a managed layer that gives none
- **THEN** the local layer is not taken, status naming the key, and the host names no root (C.7)

### Requirement: The managed layer says which kinds the host takes

The host's configuration SHALL read `[host] kinds` from the managed layer alone: a table of one list, `only` or `except`, of one kind at least, each a source and a name, with a version or none. Under `only` the host takes no kind that is not named, under `except` each one, and with no key every kind. An entry with no version names each version. Any other form SHALL be refused naming `host.kinds` (C.7; `a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: Each of the two forms

- **WHEN** the unit test `the_kinds_the_host_takes_are_the_managed_layers` reads `kinds = { only = ["timber/apply"] }`, then `except` naming it and `flume/fix`, then no `kinds`
- **THEN** a kind that no list names is refused under the first and taken under the second, the kinds named the other way about, the third takes every kind, and status gives `host.kinds.only` from the managed layer

#### Scenario: A version

- **WHEN** the unit test `a_version_of_an_entry_names_that_version_alone` reads `timber/apply@1` under `only` and under `except`, and `timber/apply@1` beside `timber/apply@2`
- **THEN** version 2 is refused under the first, taken under the second and taken under the third, and another kind is refused under the first alone

#### Scenario: Any other form

- **WHEN** the unit test `kinds_taken_in_any_other_form_are_refused` reads both lists, neither, an empty one, another key, a value that is no list, a bare name, a version that is no whole number from 1 or a star
- **THEN** the configuration is refused naming `host.kinds`

#### Scenario: Kinds in the local layer

- **WHEN** the unit test `kinds_taken_in_the_local_layer_are_not_taken` reads a local layer that gives `[host] kinds`, over a managed layer that gives them and over one that gives none
- **THEN** the local layer is not taken, status naming the key, and the host takes what the managed layer says (C.7)

### Requirement: A key of the host's table that flume does not know is refused

A key of `[host]` that flume does not read SHALL refuse the configuration, naming the file, `[host]` and the key, and the closest key that flume reads there, where one is close (`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A misspelled key

- **WHEN** the unit test `a_key_of_the_hosts_table_that_flume_does_not_know_is_refused` reads a `[host]` that gives `kind`, one that gives `quarterdeck`, and one that gives every key that flume reads
- **THEN** the first is refused naming `kind` and `kinds`, the second naming no other key, and the third is read

### Requirement: The managed layer's set table

The managed layer MAY give `[set]`, the set of tools that the host runs together with flume, as the configurer that installed them names it: `version`, the set's version, and `[set.tools]`, each tool of the set by its name, with its version. A configuration that gives no `[set]` SHALL read no set. Status SHALL give each value with its layer (C.7; `flume-reads-the-sets-versions-from-its-managed-layers-set-table`).

#### Scenario: A set and its tools

- **WHEN** the unit test `the_sets_versions_are_the_managed_layers` reads a managed layer that gives `[set] version = "0.55.4"` and `[set.tools]` with `weir = "0.125.0"` and `boom = "0.38.0"`
- **THEN** the host reads the set at `0.55.4` with `boom` at `0.38.0` and `weir` at `0.125.0`, and status gives `set.version`, `set.tools.boom` and `set.tools.weir`, each from `managed`

#### Scenario: A set with no tools named

- **WHEN** the same test reads a managed layer that gives `[set] version = "0.55.4"` and no `[set.tools]`
- **THEN** the host reads the set at `0.55.4` with no tool named

#### Scenario: No set

- **WHEN** the same test reads a managed layer that gives no `[set]`
- **THEN** the host reads no set

### Requirement: A set table that does not read is refused

A `[set]` SHALL be refused naming its key, as any key of the managed layer that does not read is, where it gives a key it does not read, lacks `version`, gives a value that is not a string, gives a version or a tool's name not of version 5's forms, or names more than 63 tools other than `flume` (C.7; `flume-reads-the-sets-versions-from-its-managed-layers-set-table`).

#### Scenario: A key the set does not read

- **WHEN** the unit test `a_set_that_does_not_read_is_refused` reads a managed layer that gives `[set] channel = "beta"` beside its version
- **THEN** the configuration is refused naming `set.channel`

#### Scenario: A set with no version

- **WHEN** the same test reads a managed layer that gives `[set.tools] weir = "0.125.0"` and no `[set] version`
- **THEN** the configuration is refused naming `[set] version`

#### Scenario: Versions and names that do not read

- **WHEN** the same test reads a managed layer that gives `[set] version = "v0.55.4"`, then a version of 65 characters, then a version of `55`, an integer, then `[set.tools]` naming `Weir`, then naming `weir` at `latest`
- **THEN** each is refused, naming `set.version` for the first three, `set.tools.Weir` for the fourth and `set.tools.weir` for the fifth

#### Scenario: Too many tools

- **WHEN** the same test reads a managed layer whose `[set.tools]` names 63 tools other than `flume`, and then 64
- **THEN** the first is read with its 63 tools, and the second is refused naming `[set.tools]`

### Requirement: The local layer sets no set table

A local layer that sets any key of `[set]` SHALL not be taken, as for any key outside C.7's list (C.7; `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: The local layer gives a set's version

- **WHEN** the unit test `the_local_layer_sets_no_set` reads a managed layer that gives `[set] version = "0.55.4"` under a local layer that gives `[set] version = "0.56.0"`
- **THEN** no key of the local layer is taken, the host reads the set at `0.55.4`, and status names `set.version`

### Requirement: The host says where a tool's plugin stands

The managed layer and the local layer MAY give `[plugins]`, a table of absolute paths by plugin name, the local layer's over the managed layer's name by name. A value that is no absolute path SHALL refuse every launch and start, naming the key. The Nix module's settings SHALL take the table and write it.

#### Scenario: A table read

- **WHEN** the managed file gives `[plugins] queue = "/opt/queue"` and the local file `[plugins] queue = "/home/a/queue"`
- **THEN** the plugin `queue` stands at `/home/a/queue`

#### Scenario: A relative path

- **WHEN** a layer gives `[plugins] queue = "queue"`
- **THEN** every launch and start is refused naming `plugins.queue`

### Requirement: The host's servers key stands in agents alone

`servers` SHALL be a key of the host's `[agents]` and of no other table: one in a stream's, a repository's or a kind's table SHALL refuse the configuration naming the table.

#### Scenario: In a kind's table

- **WHEN** the host gives `[kinds.fix.agents] servers = "account"`
- **THEN** every launch and start is refused naming `kinds.fix.agents`, `servers` and `[agents]`
