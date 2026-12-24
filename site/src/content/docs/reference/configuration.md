---
title: Configuration
description: The host's configuration and its sources of kinds and roles, the repository's .config/flume.toml, the locks of kinds, the kind format, and the variables flume reads.
sidebar:
  order: 2
---

flume reads the host's configuration with its sources of kinds, the
repository's `.config/flume.toml`, a launch's own declaration of kinds
when it names one, and the locks of kinds. Every part of each is
optional.

## The host's configuration

Two files in `$XDG_CONFIG_HOME/flume/`, `~/.config/flume/` by default,
read as one at each command, and its agents' settings at each agent's
start ([two layers](/guides/agent-settings/#two-layers)):

- `config.toml`, the managed layer, written by whoever manages the
  host, whole by flume's Nix module on a host that installs flume
  with Nix ([install with Nix](/install/#install-with-nix)). A
  file that is not there is an empty one. A file flume cannot
  read, or that holds a key flume does not know, makes every command
  refuse, naming its faults ([what refuses](#what-refuses)).
- `config.local.toml`, the local layer, read over the managed one key
  by key. It sets only a stream's `max_agents`, `priority`,
  `session` and `multiplexer`, the `session` it names for a kind or a kind's stage, a
  label's `owed` and `reserved`, each selector's `stream` and `label`
  ([local selectors](#the-local-layers-selectors)), each source of `[context]`, and every
  agents table.
  Each of a program's own settings and each program's `file` is a key
  of its own there. A local file that sets any other key, or that
  flume cannot read, is not taken at all, and status names each key or
  the fault.

flume writes neither file.

A length of time in either file is a string of a whole number and one
unit: `s` seconds, `m` minutes, `h` hours, `d` days or `w` weeks, as
`"90s"`, `"2h"` or `"7d"`. One with no unit refuses the file, and the
words give the value to write.

```toml
[host]
max_agents = 8
multiplexer = "herdr"
terminal_app = "ghostty"
pool = "work"

[streams.work]
title = "Work Agents"

[streams.work.kinds.research]
session = "work-design"

[streams.personal]
max_agents = 3
pool = "personal"
terminal_app = "terminal"
title = "Personal Agents"

[pools.work]
strategy = "fill-first"
accounts = [
  { name = "work-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-1" }, max_agents = 4 },
  { name = "work-2", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-2" } },
]

[pools.personal]
strategy = "least-busy"
accounts = [{ name = "personal", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-personal" } }]

[agents.programs.claude]
file = "~/.config/agent-launcher/claude-settings.json"

[agents.streams.personal]
model = "sonnet"
keep_open = "15m"
hibernate_after = "30m"

[kinds.change.agents]
model = "opus"
effort = "high"

[kinds.change.agents.stages.verify]
instructions = "Check every scenario of the change's specs."

# a clone whose origin is on no forge, named by its folder
[[selectors]]
match = { repository = "~/src/notes" }
stream = "personal"

# a clone whose origin is git@github.com:acme/acme.git, named by its address
[[selectors]]
match = { repository = "acme/acme" }
stream = "work"

[repositories."acme/acme".kinds.fix.agents]
instructions = "Run the tests with `just test`."

[repositories."acme/upstream-fork".agents.programs.claude.settings]
attribution = { commit = "", pr = "", sessionUrl = false }
```

### `[host]`

| Key | Values | Meaning |
|---|---|---|
| `max_agents` | a whole number from 1 | The bound on agents running at once on the host, every caller's and every stream's counted together. A stage starts only while the host is under it and otherwise waits for room. With none, and no stream's bound, every stage starts at once and the host has no queue. |
| `multiplexer` | `"herdr"`, `"rex"`, `"printed"` | The multiplexer a stream's agents run in where the stream names none: herdr panes, blocks in Rex servers of flume's own, each session's at `<state>/terminal/rex/<session>.sock`, or a command flume prints for you to run. `"printed"` where none is given. Any other name makes every command refuse, naming the terminal profiles there are. |
| `view` | `"terminal"`, `"app"` | How `flume open` shows a stream's agents where the stream names none: in a window of a terminal app, or in the multiplexer's own app. `"terminal"` where none is given. |
| `terminal_app` | `"ghostty"`, `"terminal"`, `"printed"` | The program that opens a stream's window where the stream names none: Ghostty, Terminal.app on macOS, or none, `flume open` printing the line to run. `"printed"` where none is given. Any other name refuses each stream's `flume open` that takes it, naming the window profiles there are; every other command runs. |
| `pool` | a pool's name | The pool of a place whose stream names none. With none, such a place's agents run under no account. |
| `ends_expire` | a length of time, `"48h"` or `"2w"`, its number from 1 | How long an end may stay pending for a recipient before status shows it expired: a week, `"168h"`, where none is given. An expired end is never dropped; it stays pending, shown expired with its recipient and whether anything was ever confirmed under that name, until the recipient confirms it ([flume confirm](/reference/commands/#flume-confirm)). Each end's delivery takes the span as it stands when the end's delivery is recorded. `"0s"` and any other form refuse the configuration, naming `ends_expire`. |
| `max_settles` | a whole number from 1 | The most places flume host's watch settles at once. At each settle of its watch, flume host begins the settle of each place where something is pending in that place's own task, so a place whose settle waits on the merge queue or another tool holds no other place and not the watch; a place whose settle still runs is passed over until it ends, and a place past the count waits for a settle to end. A retry, a message or an agent's own quiet settles its place at once, outside the count. `8` where none is given. The managed layer alone gives it: a local layer that sets it is not taken. Any other value refuses the configuration, naming `max_settles`. |
| `readers_with_storage` | a list of recipients' names, such as `["runner"]` | Each recipient that keeps its own position in a store of its own and reads past it by [`flume inbox --after`](/reference/commands/#flume-inbox). For each, flume holds no position, sends no notice or batch, records no hand-over, wakes nothing, keeps no record of a place for it and refuses no drop for it; status shows it keeping its own position, never pending or expired, and its `flume confirm` is refused. None where none is given. The managed layer alone gives it: a local layer that sets it is not taken. A value that is not a list of non-empty names refuses the configuration, naming `host.readers_with_storage`. |
| `clones` | an absolute path, or one beginning `~`, the home, such as `"~/.local/share/boomdrive/repositories"` | The root of the host's one clone of each repository, the bare repository `<clones>/<owner>/<name>/<name>.git`. flume host finds the repository of a launch the cloud offers there alone, by the offer's `owner/name`, and launches its place in the folder `<clones>/<owner>/<name>`; no bare repository there is the lack `repository`, and the offer is declined with it ([flume's store](/reference/state/)). flume makes no folder of its own there and clones nothing. [`flume clone <owner/name>`](/reference/commands/#flume-clone) gives the folder of a repository's clone there and when it was last fetched. With none, the host keeps no clone flume finds by an address, and lacks the repository of every offer. The managed layer alone gives it: a local layer that sets it is not taken. Any other form refuses the configuration, naming `host.clones`. |
| `main_checkouts` | an absolute path, or one beginning `~`, the home, such as `"~/Code"` | The root of each drive's main checkouts: flume host keeps, for each repository that a drive of the accounts' `host.toml` files registers, a worktree of the host's clone of it at `<main_checkouts>/<owner>/<name>`, detached at origin's default branch as the host's fetcher last fetched the clone, and, where the host's own `host.toml` asks, each drive's VS Code workspace beside them ([`flume host`](/reference/commands/#the-main-checkouts)). With none, or with no `clones`, flume host keeps no main checkout and no workspace. The managed layer alone gives it: a local layer that sets it is not taken. Any other form refuses the configuration, naming `host.main_checkouts`. |
| `fetcher` | `"git"`, `"sluice"` | The host's fetcher, through which each act reads the head of its base: a launch, a move of a standing role's checkout, a submit of a base place and a take, where the merge queue says the base lives, else at `origin`; and through which a launch records a default branch the copy lacks. `"git"` fetches for flume itself at a launch alone, one fetch of the remote in each floor of 10 seconds, which keeps when it began and ended in flume's state folder, and reads the copy for every other act. `"sluice"` asks sluice host, whose version must be 0.129.0 or later by SemVer precedence, for each head by its `refresh`, and flume calls no remote itself. The guard of an agent's call to a remote reads it too: under `"sluice"` it refuses `git fetch`, `git pull`, `git ls-remote` and `git remote update` in a place's own session, whatever the place's merge queue, and under `"git"` it lets them go ([the guard](/guides/claude-code/#what-each-hook-does)). `"git"` where none is given. The managed layer alone gives it: a local layer that sets it is not taken. Any other word refuses every command that builds flume's core, naming `host.fetcher`, `sluice` and `git`. |
| `kinds` | `{ only = ["timber/apply"] }` or `{ except = ["timber/apply"] }` | Which kinds of work the host takes, whatever a repository or the cloud asks for. Under `only`, the host takes the kinds named and no other; under `except`, every kind but those named. So a kind added later is refused under `only` and taken under `except`. Each kind is its source and its name, `flume/fix`, or `repo/<name>` for one that a repository declares, and is matched on what the launch's name resolves to. A name alone stands for each version of the kind; with a version, `timber/apply@1`, it stands for that one alone, so `only` can hold an old version and a new one beside each other, and `except` can leave out one. A launch of a kind not taken is refused with `this computer's settings take only timber/apply` or `take no timber/apply`, and makes nothing; where `only` holds another version of the kind, the words name both, `take only timber/apply@1, not timber/apply@2`; an offer of one is declined as `kind` with those words. A place that stands when the key is written keeps its work and its session, and its next start or resume is refused with the words until the settings take its kind. Status says it once in its host part, and flume host as it starts. Every kind is taken where none is given, and where the host has no `config.toml`, so check the line before the host joins a drive. It holds for each drive that the host serves. The managed layer alone gives it: a local layer that sets it is not taken. Both lists, neither, an empty one, a bare name or a star refuse the configuration, naming `host.kinds`. |
| `inbox` | `"millpond"` | The host's inbox, which keeps each standing follow of a drive whose sources this host runs, `sources`, as a source of the drive's settings ([a drive's follows](#a-drives-follows)). `"millpond"` reads the drive's settings with `millpond settings` and records new ones with `millpond settings --set`. With none, the host keeps no drive's follows. The managed layer alone gives it: a local layer that sets it is not taken. Any other word, or a value that is not a string, refuses the configuration, naming `host.inbox` and `millpond`. |
| `sources` | a list of drives' ids, such as `["drv-a"]` | The drives whose sources this host runs. Each standing follow of such a drive becomes a source of the drive's settings on this host, through `inbox`, and a follow that ends leaves it ([a drive's follows](#a-drives-follows)). Name each drive on one host of the drive alone: two hosts that name one drive each record its settings, and the newest record stands. With none, the host records no drive's follows. The managed layer alone gives it: a local layer that sets it is not taken. A value that is not a list of non-empty ids refuses the configuration, naming `host.sources`, and a list that names a drive while `inbox` is not given refuses it, naming `host.inbox`. |
| `pin` | a list of dotted keys, such as `"streams.work.max_agents"` | The keys the local layer may not set over the managed one. Each names a key the local layer could set, or a table of such keys, as `"streams.work"` does, or `"selectors"`, which holds every local selector ([local selectors](#the-local-layers-selectors)). A local key a pin holds is passed over, status naming it with its pin, and the rest of the local file is taken. |

### A drive's follows

A drive can follow another drive's releases on one channel. Each follow
that stands reads repositories of the followed drive, and each of
those repositories' packages. The cloud tells flume host each drive's
follows that stand, whole, at each connection and at each change of
them. On the host whose `[host] sources` names the drive, the host's
inbox keeps them as one source of the drive's settings, whose source
headwater declares and reads. For each repository of each follow, in
the order the cloud gives them, the source holds one entry naming the
follow's id, the repository and its packages; a follow that reads no
repository has no entry:

```toml
[adapters.headwater-follows]
host = "deneb"
schedule = "0 * * * *"

[[adapters.headwater-follows.config.follows]]
follow = "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60"
repository = "madswan/web"
packages = ["pkg:github/madswan/web"]
```

The inbox edits the settings as recorded, and every other table, key
and comment stays as it was:

- Where the settings already name each entry, the entries and each
  entry's packages taken as sets, it records nothing.
- Where the source stands, it replaces the source's `config.follows`
  alone. A `host` or `schedule` you set on the source stays, so you can
  move the source to another host or run it at another time.
- Where no source stands, it adds one, whose `host` is this host's name
  as millpond gives it and whose `schedule` is each hour, `0 * * * *`.
- Where no follow reads a repository, the source goes whole, and where
  none stood, it records nothing.

Settings that do not read as TOML are never written over: the inbox
refuses them, naming the drive and why. flume host says each recording
and each refusal in one line ([`flume host`](/reference/commands/#flume-host)).
Until headwater declares the source, millpond's status names it as a
source that no declaration of the host declares, and the drive's other
sources run as before.

### `[streams.<stream>]`

A stream the host runs places in
([streams](/guides/agent-settings/#streams)). The stream
`default` always stands, holding every place nothing names a stream
for; a `[streams.default]` table gives it keys of its own.

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `max_agents` | a whole number from 1 | the bound on the stream's agents running at once, within the host's | the host's bound alone |
| `priority` | a whole number, negative allowed | the stream's priority among streams, higher starting first: waiting stages start by it first, then by their place's | `0` |
| `pool` | a pool's name | the pool its places' agents take accounts from | `[host] pool` |
| `threshold` | a whole percent from 1 to 100 | of any of an account's usage windows, past which an account of its pool takes no new start of the stream's agents until that window resets; the pool's threshold still holds every stream's starts ([a threshold](/guides/agent-settings/#a-threshold)) | the pool's threshold alone |
| `session` | a session's name; under herdr 1 to 64 ASCII letters, numbers, `.`, `_` and `-`, not `.` or `..`, any other refused when the file is read | the herdr session its agents open in, but those of a kind or a stage it names another for ([a stream's sessions](/guides/agent-settings/#a-streams-sessions)) | the stream's own name, and flume's own session for `default` |
| `multiplexer` | `"herdr"`, `"rex"`, `"printed"` | the multiplexer its agents run in, read at each start; an agent stays in the one it opened in ([a stream's multiplexer](/guides/agent-settings/#a-streams-multiplexer-and-view)); under Rex each of its sessions is a Rex server of flume's own at `<state>/terminal/rex/<session>.sock` ([places under Rex](/guides/places-and-herdr/#places-under-rex)) | `[host] multiplexer` |
| `view` | `"terminal"`, `"app"` | how `flume open` shows its agents | `[host] view` |
| `terminal_app` | `"ghostty"`, `"terminal"`, `"printed"` | the program that opens its window | `[host] terminal_app` |
| `title` | a string | its window's title, which a window manager can file the window by | the stream's name |

The local layer may set a stream's `max_agents`, `priority`, `session`
and `multiplexer`, and the `session` of its tables for its kinds and their
stages, so you can try a multiplexer on one stream of your host.
Its `pool`, `threshold`, `view`, `terminal_app` and `title` are the
managed layer's.
A stream whose `multiplexer` names no terminal profile flume carries
refuses each launch and each start on it, naming the stream, the name
and the profiles there are, and every other stream runs. One whose
`terminal_app` names no window profile refuses its `flume open` alone.

### `[streams.<stream>.labels.<label>]`

A label's share of the stream's agents
([labels](/guides/agent-settings/#labels)). The stream holds it
only where it states `max_agents`, and what its labels are owed together
is no more than its `max_agents`.

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `owed` | a whole number of agents from 0 | how many of the stream's agents the label's places are first in line for: while it runs fewer, its stages start before the stream's others, whatever their priorities; one it does not use is lent while it has nothing waiting, and is its own again at the next agent to end | `0` |
| `reserved` | a whole number of agents from 0, no more than `owed` | how many of those are held for the label alone: an agent it holds reserved and does not use stays empty for its own next stage and is never lent | `0` |

A label's table holds `owed` and `reserved` alone. Any other key,
`reserve` and `keep_free` among them, refuses the file, naming it
([what refuses](#what-refuses)).

### `[streams.<stream>.kinds.<kind>]`

The session the stream opens one kind's agents in, beside its own
([a stream's sessions](/guides/agent-settings/#a-streams-sessions)).
The kind is named as `[kinds.<kind>]` names it, whatever source and
version it resolves to.

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `session` | a session's name; under herdr 1 to 64 ASCII letters, numbers, `.`, `_` and `-`, not `.` or `..`, any other refused when the file is read | the session the kind's agents open in, every stage of the kind but one its own table names | the stream's own |
| `stages` | a table of tables, one for each stage by its name in the kind | the sessions of the kind's stages | none |

### `[streams.<stream>.kinds.<kind>.stages.<stage>]`

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `session` | a session's name; under herdr 1 to 64 ASCII letters, numbers, `.`, `_` and `-`, not `.` or `..`, any other refused when the file is read | the session that stage's agents open in | the kind's, else the stream's own |

```toml
[streams.work.kinds.research]
session = "work-design"

[streams.work.kinds.release.stages.review]
session = "work-review"
```

Each table is read at each start of its kind's or its stage's agents,
and a table for a kind or a stage the place does not run is ignored. A
session a stream names here is that stream's alone. The local layer
may set each `session`, as `streams.work.kinds.research.session` and
`streams.work.kinds.release.stages.review.session`. The managed layer
may pin either, or a table holding them, as `"streams.work.kinds"`.

### `[pools.<pool>]`

A pool of accounts
([pools of accounts](/guides/agent-settings/#pools-of-accounts)).
It may hold accounts of several programs. A stage whose layers name its
program takes only that program's accounts. A stage whose layers name
none takes the accounts whose program can run it, its mode mapped and
its model, effort, instructions and own settings taken, and runs the
program of the account chosen. flume's default, `claude`, names the
program only for an agent with no pool. The intent keeps to the program
its last agent ran, and a conversation goes to no other program.

| Key | Values | Meaning |
|---|---|---|
| `strategy` | `"fill-first"`, `"least-busy"`, `"most-left"` | how an account is chosen. `fill-first`: the first usable one in order. `least-busy`: the usable one running the fewest of flume's agents, equals in order. `most-left`: the usable one with the most of its allowance left by its reading ([an account's reading](/guides/agent-settings/#an-accounts-reading)). Required. |
| `threshold` | a whole percent from 1 to 100 | of any of an account's usage windows, past which the account takes no new start until that window resets, under every strategy ([a threshold](/guides/agent-settings/#a-threshold)). `100` where left out. |
| `accounts` | a list of tables | the pool's accounts, in order, at least one |

Each account:

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `name` | a string | the account's name, unique in its pool | refused |
| `program` | a string | the program it runs, such as `claude` or `codex`; it takes only stages of that program. A stage whose layers name no program takes it where that program can run the stage, and then runs that program ([a pool chooses the program](/guides/agent-settings/#a-pool-chooses-the-program)). A pool with no account of a program that can run a stage refuses that stage | refused |
| `env` | a table of strings | its agents' environment, over the login environment, beside the [drive variables](#drive_variables) | no variable |
| `max_agents` | a whole number from 1 | the bound on agents running under it at once | no bound of its own |
| `usage` | a path | the file of your host's own reading of the account, which flume takes as its reading where it is newer than its sessions' ([the host's reading](/guides/agent-settings/#the-hosts-reading)) | no host's reading |

In `env`, a leading `~` is your home and `$VAR` or `${VAR}` a variable
of your login environment, read at each start. A variable the login
environment lacks refuses that start, naming it and the account.

An account's reading is the usage windows its agent program reports in
the sessions flume starts, which flume keeps in the account's own
document, or your host's own reading in the file its `usage` names,
where that is newer ([an account's
reading](/guides/agent-settings/#an-accounts-reading)). Its
`usage` reads `~` and `$VAR` as `env` does, at each read, and status
gives it as `<set>`. An account that names any other key is refused.

### `[telemetry]`

Whether flume reports its places to a collector of OpenTelemetry's
format on the host, and to which
([what flume reports off the host](#what-flume-reports-off-the-host)).
The managed layer alone gives it: a local layer that sets any key of it
is not taken, as for any key the local layer may not set. With no
`[telemetry]` table, flume sends nothing.

```toml
[telemetry]
send = true
collector = "http://localhost:4318"
logs = false

[telemetry.attributes]
"deployment.environment" = "lab"
```

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `send` | `true`, `false` | whether flume sends anything | `false` |
| `collector` | `http://`, a host of the loopback (`localhost`, an address of `127.0.0.0/8` or `[::1]`), `:` and a port, then at most a path | where flume sends, as OTLP over HTTP in protobuf, at its `/v1/traces`, `/v1/metrics` and `/v1/logs`; a final `/` is taken off | none, and a table whose `send` is `true` refuses |
| `service` | a string | the service flume reports as | `"flume"` |
| `traces`, `metrics`, `logs` | `true`, `false` | whether that signal goes | `true` |
| `[telemetry.attributes]` | a table of strings | attributes every signal's resource names beside flume's own; a `host.name` among them names the host in place of [its own name](/reference/commands/#flume-host-attach) | none |

`OTEL_SDK_DISABLED=true` in a command's environment turns every signal
off for that command, and `OTEL_TRACES_EXPORTER`, `OTEL_METRICS_EXPORTER`
or `OTEL_LOGS_EXPORTER` at `none` turns that one off. No variable turns
a signal on or names where one goes: flume reads no other of
OpenTelemetry's variables, and a caller's `OTEL_EXPORTER_OTLP_*` never
reaches what flume sends. Status gives each key with its layer.

### What flume reports off the host

Where `[telemetry]` sends, flume reports each place as one trace. The
place has a span of its own from its launch to its tidy, its drop or
its done. Beneath it, each start of a stage is a span from the start to
how it ended. It ended delivered, short, finished, lost, stopped or
never begun, or a fresh start replaced it; a short end says whether it
needs an answer or found work.

Each wait of the place is a span too, naming whom the place waited on
and for what. Its caller is waited on for an answer or another
move, and the host for room. The merge queue is waited on from the
submission to its landing or its refusal. A person is waited on while
the agent asks or its program shows a dialog. A wait's span says whether
it stalled.

A record goes at each change: a start, an end, a wait begun or ended, a
stall and a stuck stage. Under a start's span go `agent unknown`,
once a watch on its agent's exit is out of reach, `agent exited`, and
`agent holds room`, once a settle reads the agent of a start closed
never begun not quiet. A backend so shows a place as it stands before
its spans end.

```text
place  fix--accounts   intent accounts
├─ code, start 1        1h00   ended short, needs an answer
├─ wait: caller, answer 0h40
├─ code, start 2        0h38   delivered
└─ wait: merge queue    0h50   landed
```

Every span and record names the place's repository, kind and its
version, name, base, stream, intent and mark. It names the stage and
start it concerns. A start's span also names its agent's program, the
conversation the agent runs, as `session.id`, and its account. The
records `agent unknown` and `agent holds room` name the room the start
holds: the stream, its account as `flume.account`, `<pool>/<account>`,
and its label as `flume.label`, each where it runs under one.

While flume sends, each agent it starts gets the place's facts, its
stage and its start in `OTEL_RESOURCE_ATTRIBUTES`, after the pairs its
own environment gives there. While traces go, it also gets a
`TRACEPARENT` naming its start's span. What the agent program reports,
and what a command the agent runs reports, so names the place and nests
under the start.

No word of a brief, a prompt, a stop-short, an answer or a
failure leaves the host, and no path does. flume's own warnings go as
records in its own words, each path replaced by `<path>` and each value
shaped as a credential by `<set>`.

flume's metrics give each start's time, each wait's time, the stalls
and the stuck stages. A settle of every place adds the places standing
by kind, state and whom they wait on, and each stream's agents and
room. No metric names a place, an intent, a mark, a conversation, an
account or a label, so the metrics grow with the kinds a host runs and
never with its places.

flume reads nothing back. A command writes its answer, then sends what
it holds, within three seconds. A collector that refuses or never
answers loses those signals and changes nothing flume does, and nothing
is sent again. Status and the list send nothing.

### `[set]`

The set of tools that the host runs together with flume, as the
configurer that installed them writes it: the set's version, and each
tool of the set with its version. flume host tells the cloud these
versions on each account's socket
([`flume host`](/reference/commands/#flume-host)). The managed layer
alone gives it: a local layer that sets any key of it is not taken, as
for any key the local layer may not set. With no `[set]` table, flume
names no set, and tells its own version alone.

```toml
[set]
version = "0.55.4"

[set.tools]
sluice = "0.125.0"
boom = "0.38.0"
```

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `version` | a version | the set's version | none, and the table refuses |
| `[set.tools]` | a table of versions, each by its tool's name, naming at most 63 tools other than `flume` | each tool of the set with its version | no tool |

A version is 1 to 64 characters, a digit first, then letters, digits,
`.`, `+`, `_` and `-`, as `0.55.4`, `0.56.0-beta.1+build.7` or
`0-unstable-2026-12-01`. A tool's name is 1 to 64 lowercase letters,
digits and `-`, a letter or a digit first, as `sluice` or `claude-code`.

flume's own version is always the one its package names beside its
executable, never one the table gives: flume passes over a `flume` that
`[set.tools]` names, since a host can install a flume of its own beside
the set's. A flume whose package names no version names no `flume`
among the tools. Status gives each key with its layer.

### A repository's name

`[repositories."<repository>"]` and every table under it name a repository by
its address, `<owner>/<name>` as its clone's `origin` remote gives it
on its forge. An origin of `git@github.com:acme/acme.git`,
`https://github.com/acme/acme` or `ssh://git@git.example.org/acme/acme.git`
gives `acme/acme`. A key matches exactly, its case as written and with
no star. An origin that is a folder on the host, or whose path has one
part or three, gives no address. A clone with no address, or no origin,
goes by its folder, a leading `~` in the key your home.

Where the configuration has a table under a repository's address, that
table comes first and is the repository's whole table: a table under
its folder is not read for it. Where none names the address, the
folder's table is read, so a file that names repositories by folder
reads as before. A launch reads the address from the clone it runs in,
or the folder `--repository` names, and its place keeps it, so the
place's later starts read the tables for that address. flume finds no
clone by its address: `--repository acme/acme` is the folder
`acme/acme`. Status gives each place's address beside its folder.
The host's selectors name a repository the same way
([`[[selectors]]`](#selectors)).

### `[[selectors]]`

The host's selectors give each place its stream and its label, in one
table. Each `[[selectors]]` section is one selector:

| Key | Values | Meaning |
|---|---|---|
| `match` | a table of `repository`, `kind` or both, each a string | the places the selector speaks for: those of the repository, of the kind, or of the kind in the repository. A repository is its address, `<owner>/<name>`, or its folder, a leading `~` your home ([a repository's name](#a-repositorys-name)) |
| `stream` | a stream's name | the stream of a place it matches, where the launch names none |
| `label` | one word of letters, digits, `-` and `_` | the label of a place it matches, read at each start |

A selector gives a `stream`, a `label` or both.

```toml
[[selectors]]
match = { repository = "boomdrivedev/blueprints", kind = "research" }
stream = "boomdrive-talks"

[[selectors]]
match = { kind = "fix" }
label = "operation"

[[selectors]]
match = { repository = "boomdrivedev/blueprints" }
stream = "boomdrive"
label = "planning"
```

For a place, flume takes the first selector that gives what it asks, in
one order: the selector for its repository and kind, then the one for
its kind, then the one for its repository. Its stream and its label are
each taken so, from the same selectors in the same order. The order is
the match's: where a selector stands in the file changes nothing. Above,
a research place of `boomdrivedev/blueprints` runs in `boomdrive-talks`
and every other place of it in `boomdrive`; a fix of any repository has
the label `operation`, and every other place of `boomdrivedev/blueprints`
`planning`. A place's stream is taken at its launch: the launch's
`--stream`, else the selectors', else its attached drive's own, else
`default`, and holds until a live control's move of the place
([a place's stream](/guides/agent-settings/#a-places-stream)). Its label is
read at each start: the selectors', else its kind's own
([labels](/guides/agent-settings/#labels)). Status gives each with the
selector that gave it.

A selector's `repository` matches a place's repository by its address,
exactly, its case as written and with no star, where any selector names
that address; otherwise it matches by its folder. Where one selector
names `acme/acme`, a selector naming the folder of a clone of
`acme/acme` gives its places nothing. Where none names the address, a
selector naming the folder speaks for it, so a file that names
repositories by folder reads as before.

flume refuses the file, naming the selector by its match as TOML
writes it, where:

- `selectors` is not a list of tables;
- two selectors have one match, a folder's `~` read as your home, so
  `~/Code/acme` and `/home/you/Code/acme` are one:
  `the selector { kind = "fix" }: two selectors have its match`;
- a `match` is missing or empty, or holds a key but `repository` and
  `kind`;
- a selector gives neither a `stream` nor a `label`, or holds a key but
  `match`, `stream` and `label`;
- a value is not of its form, a `label` that is not one word of
  letters, digits, `-` and `_` among them.

#### The local layer's selectors

The local layer may give `[[selectors]]` too, each read as the managed
layer's are. A local selector's `stream` and `label` each replace those
of the managed selector of the same match, the managed selector's other
key kept, and a local selector whose match the managed layer has none
of is added. Local selectors that refuse leave the whole local layer not
taken, and status gives the fault. `[host] pin = ["selectors"]` passes
over every local selector, status naming each by its match with the
pin, and takes the rest of the local file. Status gives each selector's
`stream` and `label` with its layer, as
`selectors[{ kind = "fix" }].stream`.

#### A stream or a label in another table

A `stream` or a `label` in `[kinds.<kind>]`, `[repositories."<repository>"]`
or `[repositories."<repository>".kinds.<kind>]` refuses the file: those tables
keep the agents' settings alone. The words name the key and the
selector to write in its place:

```text
kinds.fix.label: a place's label is given by the host's selectors, as [[selectors]] match = { kind = "fix" } label = "operation"
```

A local file that gives one is not taken, and status gives the same
words.

### `[kinds.<kind>.agents]`

Settings for a kind's agents in every repository: `model`, `effort`,
`instructions`, `mode`, `memories`, `keep_open`, `hibernate_after`,
`drive_variables` and `programs`, with
`[kinds.<kind>.agents.stages.<stage>]` for one stage's. A stage's own
setting comes before one for every stage. `instructions` is a string.
`model` is a string, its agent program's own name for a model, or a
table of programs whose values are strings, as `model = { claude =
"opus", codex = "gpt-5.5" }`, the agent's entry its program's
([the model](/guides/agent-settings/#the-model)). `effort` is a
string, its agent program's own word, as Claude Code's `low`, `medium`,
`high`, `xhigh` and `max`, or a table of programs as a model's is
([the effort](/guides/agent-settings/#the-effort)). `mode` is one of `plan`, `ask`, `edits` and `full`, or a
table of programs whose values are strings, as `mode = { claude =
"auto" }`. `memories` is `"off"` or `"program"`
([`memories`](#memories)). `keep_open` is a [length of time](#the-hosts-configuration),
as `"30m"`: how long an agent is kept open for an answer
once it stops short needing one, `"0s"` keeping none, and one hour where
no layer gives one
([how long an agent is kept open](/guides/agent-settings/#how-long-an-agent-is-kept-open)).
It is one time for every program, never a table of programs.
`hibernate_after` is a length of time too: how long a
conversation whose kind hibernates it may idle before flume hibernates
it, `"0s"` never, one time for every program too
([how long a conversation idles](/guides/agent-settings/#how-long-a-conversation-idles)).
`drive_variables` is a list of names of variables
([`drive_variables`](#drive_variables)).
`programs` is a table of programs' own settings
([`programs`](#programs)). Any other key refuses the file.
[Agent settings](/guides/agent-settings/) gives the layers and
[the mode](/guides/agent-settings/#the-mode) what each mode
means.

### `[repositories."<repository>".kinds.<kind>.agents]`

The same, for a kind in one repository. The key is the repository's
address, `<owner>/<name>` as its clone's `origin` gives it, matched
exactly, else its folder, a leading `~` in the key your home. The
address's table comes first, whole
([a repository's name](#a-repositorys-name)). It comes before the
host's settings for the kind in every repository.

### `[repositories."<repository>".agents]`

Settings for every agent of every kind in one repository: `model`,
`effort`, `instructions`, `mode`, `memories`, `keep_open`,
`drive_variables` and `programs`. The key
names the repository as `[repositories."<repository>"]` does, by its address,
matched exactly, else by its folder, the address's table first and
whole ([a repository's name](#a-repositorys-name)). It comes after the repository's tables for one
kind, and before the host's settings for the kind in every repository.
It is how a host speaks for a repository it does not write to, a fork
of another project among them
([what a commit says about who made it](/guides/agent-settings/#what-a-commit-says-about-who-made-it)).
A `program`, `env`, `beside`, `stages` or `streams` in it refuses the
file.

### `[agents.streams.<stream>]`

Settings for every agent of the places in one stream: `model`,
`effort`, `instructions`, `mode`, `memories`, `keep_open`,
`drive_variables` and `programs`. It comes after the host's
settings for a repository and for a kind, and before `[agents]`. The
stream is one a `[streams.<stream>]` table declares, or `default`. A
`program`, `env`, `beside` or `stages` in it, or a stream the host does
not declare, refuses the file. A stream's own table,
`[streams.<stream>]`, keeps its bound, priority, pool and session and
gives no setting.

### `[agents]`

Settings for every agent on the host: `model`, `effort`,
`instructions`, `mode`, `memories`, `keep_open`, `drive_variables` and
`programs`, `servers`, which this table alone gives
([`servers`](#servers)), and `streams`, the tables above. It comes after
every other host table, and before the repository's and the kind's settings.
A `program`, `env`, `beside` or `stages` in it refuses the file: the
host chooses a program by its pools' accounts, and an agent's
environment is its account's. A pane beside is the launch's to name,
and a stage's name is its kind's.

### `servers`

Whose setup every agent on the host starts with, in `[agents]` alone:

| Value | What a session starts with |
|---|---|
| `"listed"`, the default | what its stage and its repository name, and the servers of the repository's `.mcp.json` beside flume's own |
| `"account"` | its person's own setup, whole: the servers, plugins, skills and settings that the account's agent program finds by itself |

```toml
[agents]
servers = "account"
```

Another value refuses the file, naming `agents.servers`, and so does
`servers` in any other table.

No table of the host's gives `skills`, `tools`, `subagents` or
`plugins`: a kind's stage and a repository name what a session holds. A
table that gives one refuses the file, naming the key, and
`--agent skills=<value>` refuses the launch.

### `memories`

Every agents table above gives `memories`, a stage's among them, and so
does a launch's `--agent memories=<value>`:

| Value | What the session does |
|---|---|
| `"off"`, the default | it neither reads nor saves the notes that its agent program keeps between sessions |
| `"program"` | its agent program reads and saves them as it does by itself |

It resolves on its own, through the same layers as a model, whatever
`servers` says. Another value refuses the file, naming the table and
`memories`.

```toml
[agents]
memories = "off"

[kinds.desk.agents]
memories = "program"
```

### The host's `[context]`

Sources of context for every repository on the host, each as a
[repository's own](#context): `run` or `file`, and `plugin`. The local
layer may give one. A repository's source of the same name stands over it.

```toml
[context.style]
file = "~/.config/flume/style.md"
```

### `[plugins]`

Where each plugin stands on this host, a table of folders by plugin. A
kind and a repository name a plugin; the host says where it is:

```toml
[plugins]
review = "/opt/agent-plugins/review"
```

Each value is the absolute path of the plugin's folder, with no `~` and
no variable. The local layer may give it. A value that is no absolute
path refuses the file, naming the key, as does a name that is no name of
a folder. A plugin that this table does not name is looked for among the
folders the account's agent program is told to load, by the name in each
folder's own manifest. A stage whose plugin neither gives is refused at
its start, naming the plugin.

### `drive_variables`

Every agents table above, a stage's among them, gives
`drive_variables`, a list of names of variables. At each start, flume
sets each name in the agent's environment to the id of its place's
drive: the drive its launch named, or `local` for a place of `local`.
A tool the agent runs that reads its drive from a variable then reads
that drive's records. The list is taken whole from the first table
that gives it, in the order of the host's layers, so `drive_variables
= []` in a nearer table gives no variable where a farther one gives
some. No table gives one by default, and flume sets no variable of a
place's drive of its own.

```toml
[agents]
drive_variables = ["TOOL_DRIVE"]

[repositories."acme/acme".agents]
drive_variables = []
```

flume refuses the file, naming the table, `drive_variables` and the
name, for a value that is not a list of strings, a name that is not a
variable's name, letters, digits and `_` and no digit first, a name
given twice in one list, and a name that flume or the terminal sets for
every agent: one that starts `FLUME_`, and `PATH`, `SHELL`,
`OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT`. A name that the account
chosen at a start also gives in its `env` refuses that stage, naming
the variable, the account, the stage and the layer that gave
`drive_variables`; the stage starts at a retry once the configuration
is mended. A command stage's run gets none.

Only the host gives them. A repository's settings and a kind's
declaration that give `drive_variables` refuse the launch, naming the
field, and so does a launch's `--agent drive_variables=<value>`.
Status gives an agent's `drive_variables` with its layer, beside the
place's drive.

### `programs`

Every agents table above gives `programs`, a table of programs' own
settings, each entry named for a program
([a program's own settings](/guides/agent-settings/#a-programs-own-settings)):

| Key | Values | Meaning |
|---|---|---|
| `file` | a path | a settings file in the program's own words, JSON where its name ends `.json` and TOML where it ends `.toml`, its top level a table, its keys beneath `settings` |
| `settings` | a table | the program's own keys as it spells them, each taken whole, but for those the program's agent profile reserves, such as Claude Code's `crossSessionInbound`, which flume's notices own ([keys another setting owns](/guides/agent-settings/#keys-another-setting-owns)) |

```toml
[agents.programs.claude]
file = "~/.config/agent-launcher/claude-settings.json"
settings = { tui = "fullscreen" }

[kinds.fix.agents.stages.code.programs.claude]
file = "claude-fix-code.json"
```

The host reads a file with its configuration, at each start: an
absolute path, a path under `~/` as your home, or a path relative to
the configuration's own folder, `$XDG_CONFIG_HOME/flume/`. A link is
read where it leads, so a link at a path that stays names a file that
moves. flume reads no `$VAR` in a path, and no `~` or `$VAR` inside a
value. A key of Claude Code's that another setting owns, `env`,
`model`, `effortLevel`, `permissions.defaultMode` and the rest, is left out of a named
file
([keys another setting owns](/guides/agent-settings/#keys-another-setting-owns)).
Given in a table's `settings`, it refuses the launch, or the start, of
each agent the table gives settings to. A credential goes in an
account's `env`, never in `programs`: a value shaped as one refuses
the same way, and status gives it as `<set>` among the configuration's
values.

### What refuses

flume reads every key of a file before any value. The file is refused
for a key flume does not know, for a key written before its present
name, and for a length of time with no unit. One line names every such
key of the file with its table and what to write in its place:

```text
/home/you/.config/flume/config.toml: [host] agents is now max_agents; [repos."acme/web"] is now [repositories."acme/web"]; [agents] keep_open = "90" has no unit: write "90s"; [host] max_setles is no key of Flume's: the closest is max_settles
```

A key with none close to it is given the keys its table takes. A key
under an agent program's `settings` is that program's own, and flume
judges none of them.

| Written before | Now |
|---|---|
| `agents` under `[host]`, a stream or an account | `max_agents` |
| `[repos."<repository>"]` | `[repositories."<repository>"]` |
| `terminal` under `[host]` | `multiplexer` |
| `"0"`, `"90"` | `"0s"`, `"90s"` |

A `pin` names a key by its present name too. A source's file is refused
for a key flume does not know in the same words, and holds up no other
source.

flume refuses the file as well, naming the key, for:

- a `strategy` other than `fill-first`, `least-busy` and `most-left`;
- a pool's or a stream's `threshold` that is not a whole number from 1
  to 100;
- an account's `usage` that is empty or not a string;
- a stream's `pool` or `[host] pool` naming a pool no `[pools]` table
  declares;
- a pool with no accounts, or two accounts of one name;
- an account with no `name` or no `program`;
- a `max_agents` of the host, a stream or an account that is not a whole
  number from 1, naming it, `[host] max_agents is not a whole number
  from 1` say;
- a `model` or an `effort` in an agents table that is neither a string
  nor a table of programs whose values are strings, a table that names
  no program among them, naming the table and `model` or `effort`;
- a `mode` in an agents table that is neither one of `plan`, `ask`,
  `edits` and `full` nor a table of programs whose values are strings,
  naming the table and `mode`;
- a `memories` in an agents table that is neither `off` nor `program`,
  naming the table and `memories` ([`memories`](#memories));
- a `servers` in `[agents]` that is neither `listed` nor `account`,
  naming `agents.servers`, and a `servers` in any other agents table
  ([`servers`](#servers));
- a `skills`, a `tools`, a `subagents` or a `plugins` in an agents table,
  naming the key, since a kind and a repository name what a session
  holds;
- a `[plugins]` entry that is not the absolute path of a folder, naming
  the key ([`[plugins]`](#plugins));
- a `keep_open` or a `hibernate_after` in an agents table that is not
  a length of time, a table of programs among them, naming the table and
  the key;
- a `drive_variables` in an agents table that is not a list of
  variables' names, gives one twice, or names one that flume or the
  terminal sets for every agent, naming the table, the key and the name
  ([`drive_variables`](#drive_variables));
- a `[host] ends_expire` that is not a length of time of a second or more,
  naming `ends_expire`;
- a `[host] max_settles` that is not a whole number from 1, naming
  `max_settles`;
- a `[host] readers_with_storage` that is not a list of non-empty names,
  naming `host.readers_with_storage`;
- a `[host] clones` that is no absolute path and does not begin with `~`,
  or is not a string, naming `host.clones`;
- a `[host] main_checkouts` that is no absolute path and does not begin
  with `~`, or is not a string, naming `host.main_checkouts`;
- a `[host] fetcher` that is not a string, naming `host.fetcher`; a
  string other than `git` and `sluice` refuses each command that builds
  flume's core, naming `host.fetcher` and the two profiles;
- a `[host] kinds` that is not a table of one list, `only` or `except`,
  of one kind at least, each a source and a name, with a version or none, naming
  `host.kinds`;
- a key of `[host]` that flume does not read, naming `[host]`, the key
  and the closest that it reads, where one is close;
- a `[host] inbox` other than `millpond`, or that is not a string,
  naming `host.inbox` and `millpond`;
- a `[host] sources` that is not a list of non-empty ids, naming
  `host.sources`, and one that names a drive while `[host] inbox` is
  not given, naming `host.inbox`;
- a `[telemetry]` whose `send` is `true` with no `collector`, a
  `collector` that is not `http://`, a host of the loopback and a port,
  a value its key does not take, or an attribute shaped as a credential, naming the key and never its
  value;
- a `[set]` that gives no `version`, a value that is not a string, a version or a tool's name
  not of [their forms](#set), or more than 63 tools other than `flume`,
  naming the key, `set.tools.sluice is not a version` say;
- a `programs` in an agents table that is not a table of entries, or a
  TOML date or time in one, naming the key;
- a `file` that cannot be read, does not parse, holds no table at its
  top, or whose name ends neither `.json` nor `.toml`, naming the
  table's `file` and the file;
- a `program`, `env`, `beside` or `stages` in `[agents]` or
  `[agents.streams.<stream>]`, or any of those or `streams` in
  `[repositories."<repository>".agents]`, naming the table and the key;
- an `[agents.streams.<stream>]` naming a stream no `[streams]` table
  declares;
- a selector out of its form, naming it by its match
  ([`[[selectors]]`](#selectors));
- a `stream` or a `label` in `[kinds.<kind>]`, `[repositories."<repository>"]`
  or `[repositories."<repository>".kinds.<kind>]`, naming the key and the
  selector to write
  ([a stream or a label in another table](#a-stream-or-a-label-in-another-table));
- a `pin` that names no key the local layer could set, no table of such
  keys and not `selectors`;
- a `view` other than `terminal` and `app`;
- a `multiplexer`, `terminal_app` or `title` that is not a string;
- a `session` in a stream's table for a kind or a stage that is not a
  string, or a kind's `stages` that is not a table of tables.

A managed file that refuses leaves every launch and every start
refused, naming its fault, until it is mended. A local file that would
refuse, or that sets a key it may not set, is not taken: every command
runs on the managed layer alone, and status says why.

A file flume reads can still refuse a stage. A pool that holds no
account of the program a stage's layers resolve refuses that stage,
naming the stage, the pool and the program. It refuses the stage at its
launch, with nothing made, or at a later start, which reads the file as
it stands then. A
stage so refused waits for a retry
([a pool that cannot run a stage](/guides/agent-settings/#a-pool-that-cannot-run-a-stage)).

A stream's labels can refuse each of its starts, naming the stream and
why:

- a label holding more reserved than it is owed: `the label operation
  of the stream work holds 2 reserved of the 1 it is owed, and a label
  holds reserved no more than it is owed`;
- labels owed more together than the stream's `max_agents`: `the stream
  work's labels are owed 6 in all, construction 3 and operation 3, past
  its bound of 5`.

A stage so refused waits for a retry once the file is mended.

A stream's table for a kind or a stage refuses each start that reads
it, and no other, where the session it names is one another stream's
agents open in by that stream's word, its own or one it names
for a kind or a stage, naming both streams. A stage so refused waits
for a retry once the file is mended, and status gives each such table
with its refusal.

### No roles

The host's configuration names no role and no answerer: a source of the
host declares each role, in the roles file its file in `sources/` names
([a source's roles](#a-sources-roles)). A `config.toml` that gives a
`[roles]` table cannot be read, and every command refuses, naming it and
the roles file.

## The host's sources

`$XDG_CONFIG_HOME/flume/sources/`, beside `config.toml`, holds one file
per source of kinds the host declares
([kinds from a source on the host](/guides/kinds/#kinds-from-a-source-on-the-host)):

```toml
# ~/.config/flume/sources/acme.toml
kinds_dir = "~/.local/share/flume/kinds/acme"
roles = "~/.local/state/acme/flume/roles.toml"
```

| Key | Values | Meaning | Left out |
|---|---|---|---|
| `kinds_dir` | an absolute path, or one whose leading `~` is your home | the directory holding the source's packages, each at `<name>@<version>/` with its `kind.toml` at its root | refused |
| `roles` | an absolute path, or one whose leading `~` is your home | the file in which the source declares the roles it answers ([a source's roles](#a-sources-roles)) | the source declares no role |

The file's name, less `.toml`, is the source's name. flume reads every
file in the directory whose name ends in `.toml` and begins with no
`.`, a link as the file it leads to, and ignores every other entry. It
reads the directory as it stands at each launch, each wake of a role,
each `flume kinds lock` and each status, and writes nothing in it or in
a `kinds_dir`.

The sources belong to the host's configuration as its accounts do: a
person, or a program that manages the host, writes each file whole,
renames a new one over it, and deletes it. flume's Nix module writes
each source it declares, and no other
([install with Nix](/install/#install-with-nix)). `config.local.toml` declares
no source. No sources directory is a host with no sources. A `sources`
that cannot be listed, a file of that name among them, makes every
command refuse, as a `config.toml` that cannot be read does.

### A source's faults

Each of these is its source's own: it refuses every launch that names
the source, naming the file and the fault, and no other launch. The
host's part of `flume status` names it.

- a file that is not TOML;
- no `kinds_dir`, a `kinds_dir` or a `roles` that is neither absolute
  nor under `~`, or a key other than `kinds_dir` and `roles`;
- a name that is not a legal source's name;
- the name `flume`, `repo` or `launch`, the sources of flume's own
  kinds, the repository's and a launch's, which no host declares.

A `kinds_dir` that does not exist is no fault of the file's, since a
program may write the file before the packages. A launch naming that
source is refused, naming the directory as missing.

### A source's roles

The file a source's `roles` names declares the roles the source
answers, each at its address, `<stream>/<role>`, on a stream the host
declares ([roles and wake](/guides/roles-and-wake/)). The
source's own tool writes it, whole, and renames it over the old one.
flume reads it as it stands at each launch, wake, start, stall and
status, and writes nothing in it. It gives `roles` alone, a table of
entries by address, each one of three:

```toml
[roles."east/operator"]
kind = "operator"
repository = "~/src/acme-records"
name = "east"
intent = "east-operator"
answers = "Whatever reaches the stream's work from outside it, and a question no role took up."
answerer = true

[roles."east/operator".agents]
model = "opus"

[roles."east/planner"]
agent = "east-planner"
answers = "The work's scope: work outside the goal, the order of work."

[roles."north/planner"]
carried = true
answers = "The work's scope, for the stream north, which runs on another host."
```

**A run's entry**, the run flume launches for the address:

| Key | Meaning | Left out |
|---|---|---|
| `kind` | one of the source's own kinds by its name, `operator` or `acme/operator`, its version the locks' | refused |
| `repository` | the repository of the run's place; a leading `~` is your home | refused, but where `repositories` is given |
| `repositories` | a standing role's repositories, a list of locations each read as `repository` is, the first its place's repository; given in place of `repository` and `base`, each checkout at its repository's default branch ([a standing role](/guides/roles-and-wake/#a-standing-role)) | none: the run reads its `repository` |
| `priority` | a whole number, the run's priority in the host's queue | `0` |
| `base` | the base the run's place is cut from | the repository's default branch |
| `brief` | the run's brief | none |
| `name` | the run's name, which names its place `<kind>--<name>` | `<stream>-<role>` |
| `intent` | the intent the run serves | the repository and base, as for any launch |
| `intent_brief` | the words of that intent, which the run's agents start with; with no `intent` beside it, the address is declared nothing, naming the key | the claims store's, where the repository binds one that holds the intent |
| `agents` | the run's agents' settings, as a launch's `--agent` gives them: `program`, `model`, `effort`, `instructions`, `beside`, `session`, `mode`, `keep_open` and `programs`, `model` and `effort` each a string or a table of programs, and each stage's under `stages.<stage>`; a file a program's own settings name is read beside the roles file | none |
| `answers` | what the role answers, in words a stage's agent reads to choose it; with none, no prompt lists the role | none |
| `answerer` | `true` where the role stands behind its address's stream ([the answerer behind a stream](/guides/roles-and-wake/#the-answerer-behind-a-stream)) | `false` |
| `kinds` | a table of the kinds the run's session launches its projects as, each kind as a launch names it with the words of when it serves, which the run's prompt gives; flume checks none against a source | none |

**A standing agent's entry**, an agent that already runs for the role
and takes its ends as notices ([an address an agent already
holds](/guides/roles-and-wake/#an-address-an-agent-already-holds)):
`agent`, the name the multiplexer knows it by; `session`, the session it
lives in, else the session the address's stream opens its own agents
in; and `answers` and `answerer` as a run's.

**A carried address's entry**, for a stream that runs on another host:
`carried = true`, and `answers` where it gives it. flume launches
nothing for it and keeps its ends pending for the tool that carries
them.

No entry names a stream: its address names it. A run and a standing
agent run, and are found, in that stream's room, pool and terminal.

Each fault stays its own, named under the source in status, and none
refuses the host's configuration, another source or another entry:

- **a roles file** that cannot be read, is not TOML, or gives a key
  other than `roles`, declares no role;
- **an entry** declares nothing for its address where its key is no
  `<stream>/<role>` address, or where it:
  - names a kind not its source's, or a kind with a version;
  - gives an `env`, a `pool`, an `account` or a `stream`, which no role's
    entry gives, or `points`, which this flume takes for no place;
  - gives a key its form does not know, a setting no `--agent` sets
    among them;
  - names in its address a stream the host does not declare, and is not
    carried;
  - gives `agent` beside `kind` or another of a run's keys, two agents
    of one role;
  - gives `carried` beside anything but `answers`;
  - gives `kinds` beside `agent` or `carried`, whose session flume
    prompts nothing;
  - gives `repositories` empty, naming one location twice, naming two
    whose folders, each location's last part less a trailing `.git`,
    are one, or beside `repository` or `base`;
  - gives in `kinds` a value that is not words, or is empty;
- **an address two entries declare**, of one source or two, and two
  addresses whose runs would be one place, of one repository, kind and
  name, are declared by neither, each named with the other.

An address declared by nothing wakes nothing: its ends stay pending,
and status says why under the host's addresses.

## The repository's `.config/flume.toml`

flume reads it from git at a revision, never from the working copy. It
reads the `[profiles]` and `[context]` tables at the repository's default
branch as the host's copy holds it, with no fetch, and the kinds at the base's current
revision for each launch. A place keeps what its launch read. flume
never writes it.

It reads the repository's lock of kinds, `.config/flume.lock`, at the
base's current revision too, where a launch's kind needs a lock
([the locks of kinds](#the-locks-of-kinds)).

The repository's default branch is its remote's: the branch
`origin/HEAD` names in the host's copy, read with no call to `origin`.
Where the repository has `origin` and the copy names no default branch,
as a repository made by `git init` and a push, or by `git init --bare`
and then given a remote, names none, a launch records it through the
host's fetcher ([`[host] fetcher`](#host)), before it reads the binding
or its base: the git fetcher's one fetch of `origin`, which sets
`origin/HEAD` as `git clone` does, or sluice host's refresh of
`origin`. Every later read finds it in the copy with no call, and
status, a settle and a wake never record it. Where the record sets no
`origin/HEAD`, the launch takes the branch the copy names. Where the
fetcher refuses it, as with `origin` out of reach, the launch is
refused, nothing made, naming the fetcher's words, and the git
fetcher's name the command that records it with no call:

```sh
git -C <git directory> remote set-head origin <branch>
```

A repository with no `origin` has its own `HEAD`'s branch as its
default. A `HEAD` naming a branch that holds no commit names no default
branch, so a launch that names no base, and the binding's read, are
refused rather than taking it.

```toml
[profiles]
place = "git-worktree"
change = "openspec"
merge_queue = "sluice"

[context.goals]
file = "goals.md"

[context.handbook]
run = ["handbook", "print"]
plugin = "handbook"

[kinds.docs]
branch = "docs"
lands = true

[[kinds.docs.stages]]
name = "write"
prompt = "prompts/docs.md"
deliverables = ["commits"]
agents = [{ model = "sonnet" }]
on_fail = "write"

[kinds.change.agents.stages.verify]
model = "opus"

[agents.programs.claude.settings]
attribution = { commit = "Assisted-by: Claude Code", pr = "" }
```

### `[profiles]`

Binds the repository's tools, one per seam. flume reads this table and
nothing else to choose them, and never guesses a tool from another
tool's files.

| Key | Values | Meaning |
|---|---|---|
| `place` | `"git-worktree"` | How places are made: plain `git worktree`. The one place profile, and the one bound where none is named. |
| `change` | `"openspec"` | The change tool a change's stages read: OpenSpec, its change at `openspec/changes/<name>`. Needed by a kind with a `change`, `tasks` or `archived` deliverable. |
| `merge_queue` | `"sluice"` | The merge queue a landing kind's work lands through. Needed by a kind that lands. |
| `claims` | `"boom"` | The store of claims a stage that proposes proposes to: Boom. Needed by a kind with a stage that delivers `claims`. |

A name flume holds no profile for refuses the launch, naming it.

The `boom` profile runs the `boom` on the host's `PATH`, and needs boom
0.38.0 or later, the first that gives `boom wait`. A launch with a boom
older than that, or none, is refused, naming the version found and the
one needed, and so is one of a repository that Boom does not serve. A
Boom whose `boom wait --help` names `--correlation` gets the id of a
place's claims in each agent's `BOOM_CORRELATION`, and flume reads the
person's round with `boom wait --correlation <id> --timeout 0s` on the
place's drive. It reads by `--origin elaboration:<repository>/<id>` too,
the repository as Boom finds it for the repository's folder, which alone
names the claims of an older Boom
([a stage that proposes](/guides/kinds/#a-stage-that-proposes)). While a
stage waits on a round, `flume host` watches the log of Boom's store of
that drive, `boom/stores/boom_<drive>/eventlog.db` under
`$XDG_DATA_HOME`, or under `~/.local/share`, and reads the round as it
changes. It reads an intent and the claims accepted under it by `boom intents` and
`boom intent show` on the same drive; with a boom that lacks them, a
launch goes on without its intent's words.

### `[context]`

The sources that a stage's [`context`](/guides/kinds/#what-a-stage-starts-with)
may ask, each a table `[context.<name>]` of its own:

```toml
[context.goals]
file = "goals.md"

[context.handbook]
run = ["handbook", "print"]
plugin = "handbook"
```

| Key | Values | Meaning |
|---|---|---|
| `run` | a list of words, none empty | The command that prints the text: a program of the host's, by its name or its whole path, and its arguments. |
| `file` | a path relative to `.config/` | The file that holds the text. |
| `plugin` | a plugin's name | The plugin that comes with the source. A stage that asks the source starts with it, and no other stage does ([the plugin that comes with a source](/guides/agent-settings/#the-plugin-that-comes-with-a-source)). |

A source gives one of `run` and `file`. The host's configuration takes the
same table, its `file` an absolute path or one from `~`, and a source of
the repository stands over the host's of the same name.

flume reads the table and each file at the head of the repository's
default branch, never from the place, so no work changes what its own
agents start with. It reads them at each fresh start, but for `goals`,
which the launch reads once and the place keeps.

flume runs the command through no shell, in the place's folder. For a
standing role's place, that is the folder of its first checkout. The
command gets the host user's login environment and the stage's
[`drive_variables`](#drive_variables), each set to the place's drive, and
no variable of an account. On its standard input it gets one JSON object,
the entry as the stage lists it and the names of the
[rules](/reference/commands/#flume-launch) that the launch gave:

```json
{"entry":{"from":"handbook","of":"work"},"rules":["names-are-lowercase@3"]}
```

What it prints on its standard output is the text, and flume cuts and
fills nothing in it. A command that prints nothing has nothing for the
entry, which is left out. A command that exits other than 0, prints what
is no UTF-8 text or does not end in 30 seconds has failed, and the stage
[waits](/guides/callers-and-waits/#a-stage-that-waits-on-its-context).

flume's own kinds ask a source named `boom`. `["boom", "rules"]` prints
the rules that Boom keeps for the repository. A command that needs the
repository's own shell names that shell first:

```toml
[context.boom]
run = ["devenv", "shell", "--", "boom", "rules"]
plugin = "boom"
```

A key that flume does not know in this table, or a value of another
form, is no source: a launch of a kind that lists any context is refused
naming the key, and a later stage waits.

### `[kinds]`

The repository's own kinds, in the kind format below. A kind named
as one of flume's own stands over it in this repository. A
`[kinds.<kind>]` table that holds only `agents` gives settings to a
kind declared elsewhere, flume's own among them, and declares no kind.
An `env` in any agents table refuses the launch, naming the field,
since an agent's environment is its account's alone, and so does a
`keep_open` or a `hibernate_after`, since how long an agent is kept
open for an answer, or a conversation idles, is the host's or the
launch's to give, and a `drive_variables`, since the variables set to
the place's drive are the host's to give. A file an agents
table names under `programs` is a file of the repository, relative to
`.config/`, read at the same revision; one outside the repository, by
`..`, an absolute path or a link, refuses the launch.

### `[agents]`

Settings for every agent of every kind the repository runs, its own
and flume's: `program`, `model`, `effort`, `instructions`, `mode`,
`memories`, `programs`, and `skills`, `tools`, `subagents` and
`plugins`, as a kind's agents table gives them. The names in the last
four are added to those the stage's kind gives. It is flume's own table beside
`[profiles]`, read with the kinds at the base's current revision and
kept as the launch read it. The repository's tables for one kind come
before it, and it comes before a kind the repository declares. A
`stages`, `streams`, `env`, `keep_open`, `drive_variables` or `beside`
in it refuses the launch, naming the field.

## A launch's declaration

`flume launch --kinds <file>` names a file in the same format, read
from disk at the launch with its prompts beside it, the source `launch`.
Its kinds stand over the repository's and flume's own for a bare name,
for that launch alone, and need no lock. Its `[profiles]`, `[context]`
and `[agents]` tables, if any, are not read.

## The locks of kinds

A kind from a source on the host runs only where a lock records its
identity at its content's hash. A lock records flume's own kinds too,
to pick the version a launch that names none takes
([locks](/guides/kinds/#locks)). flume reads two:

| Lock | Read |
|---|---|
| `.config/flume.lock` in the repository | from git at the base's current revision, as its kinds are |
| `$XDG_CONFIG_HOME/flume/flume.lock`, the host's | as it stands at each launch |

Each is TOML, one `[[kinds]]` table per entry, `kind` its identity and
`hash` its content's:

```toml
[[kinds]]
kind = "acme/review@1"
hash = "sha256:ab12…"

[[kinds]]
kind = "acme/review@2"
hash = "sha256:cd34…"
```

A lock that is not there records nothing. A lock that cannot be read
refuses each launch that needs it, naming the file and its fault, and
no other. flume writes a lock only at
[`flume kinds lock`](/reference/commands/#flume-kinds-lock), and
never commits one: the repository's lock reaches its places once you
commit it on their base.

## The kind format

Each kind is a table under `[kinds]`, its stages an array of tables in
order. flume refuses a declaration whose fields fail, naming every field
that does, and one that holds a key the form does not have, naming the key
and the closest one. `doc` and `note` stand in each table of a kind, for
words to a person, and a table for another tool is passed over, unless its
name is close to one of the form's
([a stage's fields](/guides/kinds/#a-stages-fields)).

### A kind

| Field | Values | Meaning | Left out |
|---|---|---|---|
| `version` | a whole number from 1 | its version, shown as `<kind>@<version>` | `1` |
| `branch` | a non-empty string | the prefix of its places' branches | the kind's name |
| `starts_unready` | `true`, `false` | its first stage starts in a place whose readiness failed | `false` |
| `lands` | `true`, `false` | its work is submitted to the merge queue after the last stage | `false` |
| `agents` | a table | settings for every stage's agents, and `agents.stages.<stage>` for one stage's: `program`, `model`, `effort`, `instructions`, `beside`, `mode`, `memories`, `programs`, `skills`, `tools`, `subagents`, `plugins`, of which `model` and `effort` are each a string or a table of programs and the last four each a list of names; an `env`, a `keep_open`, a `hibernate_after` or a `drive_variables` refuses the launch | none |
| `stages` | an array of tables | its stages, at least one, or `[]` on a kind that lands, a kind with no stages | refused |
| `landing_fix` | a kind's identity with its version, as `"flume/fix@1"` | on a kind that lands with no stages, the kind its fixes run as when the merge queue sends its branch back, resolved when its place launches. A bare name, an identity with no version, or either field on a kind with stages refuses the launch | no fix |
| `max_landing_fixes` | a whole number from 0 | on such a kind, how many fixes it runs before its place waits for you | 3 |

### A stage

| Field | Values | Meaning | Left out |
|---|---|---|---|
| `name` | a non-empty string | unique in its kind | refused |
| `prompt` | a path | its prompt, relative to the declaring file's folder; for a repository, read from git at the same revision | refused |
| `standing` | a path | its standing instructions, read as its `prompt` is and given to each of its agents as written, with no part filled; one that asks for a part of a prompt refuses the launch | none |
| `deliverables` | a list of one spelling | what ends it: `commits`, `change`, `tasks`, `archived`, `claims`, `report:{{state}}/<path>` or `committed:<path>` | refused, unless `policy` is `manual`: the stage is then a conversation, ended by `flume finish` |
| `agents` | a list of one table | its agent's settings: `program`, `model`, `effort`, `instructions`, `beside`, `mode`, `memories`, `programs`, `skills`, `tools`, `subagents`, `plugins`, of which `model` and `effort` are each a string or a table of programs and the last four each a list of names, and `context`, the ordered list of what it starts with ([what a stage starts with](/guides/kinds/#what-a-stage-starts-with)); an `env`, a `keep_open`, a `hibernate_after` or a `drive_variables` refuses the launch | refused by flume, which runs one agent per stage |
| `hibernate` | `true`, `false` | flume hibernates the stage: a conversation once it idles its `hibernate_after`, any such stage's agent kept open for an answer once its time passes, and either at `flume hibernate`; the talk of an open elaboration sleeps so whatever this says | `false` |
| `makes` | a list of names | what it makes besides its deliverable, each recorded as a line of `made.jsonl` | none |
| `policy` | `auto`, `manual` | who ends the stage: `auto`, once its deliverable exists, or `manual`, which also waits for its caller's word, a retry that names the next stage, or in a statechart kind `flume finish`, `flume finish` at the last stage of a kind that lands, or `flume done` at the last stage of one that does not. A stage with no deliverable, and one that delivers `claims`, is `manual`. The keys `conversation`, `proposes`, `wait` and `ending`, which `policy` stands in for, refuse the launch | `auto` |
| `quiet` | a whole number then `s`, `m` or `h`, as `"45m"` | how long its agent may be quiet with nothing delivered before it is stuck and flume ends the stage short | 30 minutes |
| `on_fail` | a stage's name | read from the last stage: where a failed or conflicting submission sends the place back, and found work from the last stage where it names a stage before the last; found work from a last stage that names itself or none waits on an answer | the last stage |
| `max_send_backs` | a whole number from 0 | read from the last stage: how many times the place may go back before it waits for you | 3 |

### A statechart kind

A kind whose table holds `regions` in place of `stages` is a statechart
kind. A table holding both refuses the launch, naming the field.

| Field | Values | Meaning | Left out |
|---|---|---|---|
| `title` | a string | the words a person reads for the kind | refused |
| `version`, `branch`, `starts_unready`, `lands`, `label` | as a kind's | as a kind's | as a kind's |
| `regions.<region>` | a table | a region: `initial`, the state it starts at, and `states.<state>`, its states | refused |
| `states.<state>.machine` | `"stage"` | the state is a stage, running flume's stage template; any other template refuses the launch | not a stage |
| `states.<state>.params` | a table | a stage's parameters: `agents`, `join`, `deliverables`, `prompt`, `on_fail`, `max_send_backs`, `policy`, `skills`, `tools`, `subagents` and `plugins`, what each of its sessions holds, and `context`, the ordered list of what each starts with ([a stage's sessions](/guides/kinds/#a-stages-sessions)); keys flume does not name are ignored | refused on a stage |
| `states.<state>.final` | `true`, `false` | its region's run is over once it holds the state | `false` |
| `states.<state>.decision` | `{ kind, answers }` | a question its caller answers while the region holds the state | none |
| `states.<state>.transitions` | an array of `{ when, to }` | where the region moves, and on what: `final`, a stage's end; `response`, an answer; `ev`, one of `region.entered`, `stage.exit`, `place.submission` and `place.submissions` | none |
| `landing_fix` | a kind's identity | refuses the launch, until a statechart kind's landing fix is designed | none |

[Kinds](/guides/kinds/) says what each deliverable needs and how
a kind runs through, and [prompt parts](/reference/prompt-parts/)
lists what a prompt may ask for.

## Environment

| Variable | Read by | Meaning |
|---|---|---|
| `XDG_CONFIG_HOME` | every command | where the host's configuration lies, with its sources and its lock of kinds, `~/.config` where unset |
| `XDG_STATE_HOME` | every command | where flume keeps its state, `~/.local/state` where unset |
| `XDG_DATA_HOME` | every command that starts an agent | where flume writes its Claude Code plugin, `~/.local/share` where unset |
| `FLUME_RECIPIENT` | `launch`, `wait`, `inbox` | the recipient where a command names none; flume sets it on each agent and each command's run to the address of its place's agent, where the place has one |
| `FLUME_AGENT`, `FLUME_SECRET` | `needs`, `ack`, `hook` | the identity and secret of the agent's start, set by flume on each agent |
| `FLUME_PLACE`, `FLUME_STAGE` | `hook`, `wait`, `inbox` | the agent's place and stage; a command run in a role's run takes its role from `FLUME_PLACE` |
| `FLUME_RECORD` | `hook`, `ack` | the file of the start's record in the place's own folder, set by flume on each agent and each command's run; an ack is refused where it is unset |
| `FLUME_BRANCH` | `hook` | the place's branch, set by flume on an agent only where its place has one; the guard refuses a submit, merge or push only where it is set, never in a standing role's session |
| `HERDR_*` | the herdr terminal | the pane a command runs in, read as its session; stripped from every herdr call flume makes and from every `sluice` command it runs |
| `REX_BLOCK`, `REX_SERVER` | the Rex terminal | the block a command runs in, on its server, read as its session; every `REX_*` stripped from every Rex call flume makes and from every `sluice` command it runs |
