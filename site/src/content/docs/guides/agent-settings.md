---
title: Agent settings
description: The settings each agent starts with and the eight layers they come from; what a session holds and what it remembers; how long an agent is kept open for an answer; the mode an agent may act in; its program's own settings, a people's settings file and a commit's tagline among them; the streams a host runs its places in, the pools of accounts its agents run under, each account's reading of its allowance, its pool's threshold and a stream's, and how a start is checked against what it was given.
sidebar:
  order: 6
---

Each agent flume starts runs with the settings below, its program's own
among them, resolved at its start from eight layers, and under an account
of a pool when the host names one. The account gives the agent its
environment. `flume status` gives each setting of the current agent
with the layer it came from, and the account with what chose it.

## The settings

| Setting | What it is |
|---|---|
| `program` | the agent program: any program herdr starts, by its name or a path to it, such as `claude`, `codex` or `amp` ([programs herdr starts](/guides/places-and-herdr/#programs-herdr-starts)) |
| `model` | the model, in its program's own name, or a table of programs ([the model](#the-model)) |
| `effort` | how hard the model works on each turn, in its program's own word, or a table of programs ([the effort](#the-effort)) |
| `instructions` | text for the agent beyond its prompt, the last layer of its standing prompt, which may hold newlines ([what an agent starts with](#what-an-agent-starts-with)) |
| `beside` | a pane the agent's pane opens beside, under herdr |
| `mode` | how far the agent may act in its place without asking a person: one of flume's four modes, or a table of programs ([the mode](#the-mode)) |
| `keep_open` | how long the agent is kept open for an answer once it stops short needing one, as `90s`, `10m` or `2h` ([how long an agent is kept open](#how-long-an-agent-is-kept-open)) |
| `hibernate_after` | how long a conversation whose kind hibernates it may idle before flume hibernates it, in the same form ([how long a conversation idles](#how-long-a-conversation-idles)) |
| `drive_variables` | the names of variables flume sets in the agent's environment, each to the id of its place's drive, for a tool that reads its drive from a variable; only the host gives them ([the place's drive](#the-places-drive)) |
| `skills`, `tools`, `subagents`, `plugins` | what the agent's session holds, each a list of names that a kind's stage and a repository add to ([what a session holds](#what-a-session-holds)) |
| `servers` | whether each agent on the host starts with what is named for it or with its person's own setup; only the host's `[agents]` gives it ([its person's own setup](#its-persons-own-setup)) |
| `memories` | whether the agent reads and saves the notes its program keeps from one session to the next ([memories](#memories)) |
| `programs` | each program's own settings, in that program's words: a settings file and keys given inline ([a program's own settings](#a-programs-own-settings)) |

`program` defaults to `claude` only for an agent with no pool. Where
the agent has a pool and no layer names its program, the account chosen
names it ([a pool chooses the program](#a-pool-chooses-the-program)).
`keep_open` and `hibernate_after` default to `1h`, `memories` to `off`,
`servers` to `listed`, and `tools` holds the six that every stage has.
Every other setting is empty unless a layer gives it.

## What an agent starts with

Each agent starts with a standing prompt, ahead of the prompt of its
stage. It holds the texts that the stage lists as its `context`, in the
list's order and each as written, and no other ([what a stage starts
with](/guides/kinds/#what-a-stage-starts-with)):

| Text | Who gives it |
|---|---|
| the goals | the launch's `--goals`, else the repository's `[context.goals]`, else the host's |
| the words of the intent that the place serves | the launch's `--intent-brief`, else the claims store that the repository binds, by the name that `--intent` gives |
| the brief | the launch |
| any other | the source that the entry names, a command or a file ([`[context]`](/reference/configuration/#context)) |

The stage's `standing` instructions and the settings' `instructions`
follow the list, in that order, or stand where the list names
`instructions`. An entry that nobody gives is left out, and a line of
`---` stands between two texts. flume adds nothing of its own, no name,
branch or time, so two agents whose texts are the same start with the
same bytes, which a program can read from its prompt cache. A kind that
lists what is the same for much work first, and the brief late, makes the
most of it.

flume asks a source's command anew at each fresh start. The place keeps
the goals and the intent's words as its launch read them.

A claims store keeps an intent's words and not its signals, so a launch
that wants its agents to start from both gives them in `--intent-brief`.
Where the store holds no such intent or cannot be read, the launch goes
on without the words, and `flume status` says that the place holds none.

Under Claude Code the standing prompt is written to a file of the
start's own and passed as `--append-system-prompt-file`. A program with
no such way gets it at the head of its first prompt, and one started with
the settings' `instructions` is refused as before. A resumed session keeps
the texts that it started with, and a session that compacts is given
nothing again. An agent reads its intent again with
[`flume intent`](/reference/commands/#flume-intent).

## The eight layers

Each setting but the four lists of [what a session
holds](#what-a-session-holds) comes from the first of these layers that
gives it:

| Layer | Status names it | Where it is written |
|---|---|---|
| the launch | `launch` | `flume launch --agent [<stage>.]<field>=<value>` |
| the host, for a repository | `host-repository` | the host's `[repositories."<repository>".kinds.<kind>.agents]`, then its `[repositories."<repository>".agents]` for every kind |
| the host, for a kind | `host-kind` | the host's `[kinds.<kind>.agents]` |
| the host, for a stream | `host-stream` | the host's `[agents.streams.<stream>]`, for the place's stream |
| the host, for every agent | `host` | the host's `[agents]` |
| the repository | `repository` | the repository's `[kinds.<kind>.agents]`, for a kind it does not declare, then its `[agents]` for every kind |
| the kind | `kind` | the kind's own `agents` table and its stage's agent table |
| flume's default | `default` | the program `claude` for an agent with no pool, a `keep_open` of `1h`, a `hibernate_after` of `1h`, `memories` off and the tools that every stage has, and nothing else. For an agent with a pool, the account chosen names the program in the default's place, and status names its layer `account` |

Within a layer, a stage's own setting, in a further `.stages.<stage>`
table, or `--agent <stage>.<field>=<value>` at the launch, comes before
one given for every stage. In the kind's layer, a stage's own agent
table comes before the kind's `agents` table. In a repository's two
layers, the tables for one kind come before the table for every kind.
Each setting is taken whole from the first layer that gives it, and a
program's own settings key by key ([key by key](#key-by-key)).

The host's layers give `model`, `effort`, `instructions`, `mode`,
`memories`, `keep_open`, `hibernate_after`, `drive_variables` and
`programs`, and never a program, since the host chooses a program by the accounts
it pools. Any other key of a host's kind table refuses the file. Its tables
for a stream, for every agent and for all of a repository's kinds name
no stage, since a stage's name is its kind's. Each refuses a `program`,
an `env`, a `beside` or a `stages` table, naming the table and the key
([what refuses](/reference/configuration/#what-refuses)).
`beside` comes only from the launch and the kind, since where a pane
opens is the caller's to say or the kind's to need. No layer gives an
environment: an agent's environment is its account's, beside flume's
own variables and the variables of its place's drive that the host's
layers name ([the environment](#the-environment)). `drive_variables`
comes only from the host's layers.

The host's layers come before the repository's and the kind's, so a
host that gives a setting has the last word on its agents. Among them,
the tables for a repository and for a kind name the work and where it
lands. A stream's names the share of the host the work runs in, and
`[agents]` names nothing, so those two come after. A host that wants
one repository to differ from its default gives that repository's
table.

### When each layer is read

The host's layers are read from its configuration as it stands at each
agent's start, and so is every file they name. Change a model in the
host's file and retry a stage, and the next agent runs on the new model,
with no new launch. A mode, a `keep_open`, a `hibernate_after`, a
`drive_variables` or a program's own setting changed the same way reaches the next agent's
start the same way, a resume's among them, and
an agent already started keeps its own. Every other layer is
what the launch read: a place keeps its launch's settings, its
repository's and its kind's for its whole life. It keeps every file
they name as the launch read it too.

## At the launch

```sh
flume launch --kind change --name csv-export --brief "Export the ledger as CSV." \
  --agent model=sonnet \
  --agent verify.model=opus \
  --agent code.instructions="Run the tests before every commit." \
  --agent code.mode=edits \
  --agent code.programs.claude.settings.tui=fullscreen
```

The field is one of `program`, `model`, `effort`, `instructions`,
`beside`, `session`, `mode`, `keep_open`, `hibernate_after` and
`programs`, with an optional stage before it. A
setting for a stage the kind does not hold refuses the launch, naming
the stage, and so does a field that is none of these.

`mode=<mode>` gives one of flume's four modes. `mode.<program>=<value>`
gives one entry of a table of programs, and several such entries build
one table: `--agent mode.claude=auto`. A mode word and a table for the
same stage, or for every stage, refuse the launch naming both, since a
mode is one word or one table.

`model.<program>=<name>` and `effort.<program>=<word>` each give one
entry of a table of programs, and several entries for one stage, or for
every stage, build one table:

```sh
flume launch --kind fix --name parser --brief "Fix the parser." \
  --agent model.claude=opus \
  --agent model.codex=gpt-5.5 \
  --agent code.effort.claude=xhigh
```

Every stage's model here is `{ claude = "opus", codex = "gpt-5.5" }`,
and code's effort `{ claude = "xhigh" }`, each from the `launch` layer
([the model](#the-model)). A name and a table for one stage's model, or
a word and a table for its effort, refuse the launch naming both, and
so does an entry that names no program, as `model.=opus`.

`keep_open=<time>` gives how long the agent is kept open for an answer,
as `<n>`, `<n>s`, `<n>m` or `<n>h`: `--agent keep_open=3h` for an
answer you know comes late, `--agent construct.keep_open=0` for a stage
whose answer you'd rather a fresh agent take. Any other value refuses
the launch, and so does `keep_open.<program>`, since it is one time for
every program.

`hibernate_after=<time>` gives how long a conversation whose kind
hibernates it may idle before flume hibernates it, in the same form:
`--agent talk.hibernate_after=20m`, or `--agent hibernate_after=0` for a
conversation that should idle in its pane all day. Any other value
refuses the launch, and so does `hibernate_after.<program>`.

`drive_variables=<value>`, for every stage or for one, refuses the
launch, naming it and saying that the host's configuration gives it:
the variables name tools of the host, which a caller on another host
does not know ([the place's drive](#the-places-drive)).

`programs.<program>.settings.<key>=<value>` gives one of a program's
own settings ([a program's own settings](#a-programs-own-settings)).
Its value is read as JSON where it parses as JSON, and as the text
written otherwise: `tui=fullscreen` gives a string, and
`statusLine={"type":"command","command":"line"}` a table. Several build
one entry. A key is given whole by its top-level name, so a nested one,
as `permissions.allow`, refuses the launch, and so does one key given
twice for one stage. `programs.<program>.file=<path>` names a settings
file, relative to the command's working directory, read once at the
launch.

## On the host

The host's configuration, `~/.config/flume/config.toml`, gives
settings to a kind in every repository, and to a kind in one
repository. This host runs every change on opus and every fix on
sonnet, and tells one repository's fixes how to run its tests:

```toml
[kinds.change.agents]
model = "opus"

[kinds.fix.agents]
model = "sonnet"

[repositories."acme/acme".kinds.fix.agents]
instructions = "This repository's tests need the database: run them with `just test`."
```

A repository's key is its address, `<owner>/<name>` as its clone's
`origin` remote gives it on its forge, matched exactly: a clone whose
origin is `git@github.com:acme/acme.git` is `acme/acme`. A clone with
no origin on a forge goes by its folder, with a leading `~` read as your
home. Where the configuration has a table
under a repository's address, that table is the repository's whole, and
a table under its folder is not read for it
([a repository's name](/reference/configuration/#a-repositorys-name)).
Settings for a kind or a stage the place does not run are
ignored. Each agent runs under whichever account its stage's pool
gives.

The host also gives settings to every agent it runs, by `[agents]`, to
every agent of one stream, by `[agents.streams.<stream>]`, and to every
kind in one repository, by `[repositories."<repository>".agents]`:

```toml
[agents]
model = "haiku"

[agents.streams.personal]
model = "sonnet"

[repositories."acme/acme".agents]
instructions = "Every commit in this repository names its ticket."
```

With the tables above, an agent of any kind the host names no model for
runs on haiku, or on sonnet in the `personal` stream. Every change
still runs on opus and every fix on sonnet, since the host's table for
a kind comes before its table for a stream. Every agent of every kind
in acme gets acme's instructions, but a fix there, whose own table for
acme comes first, gets that table's instructions in their place. A
stream's table names a stream the host declares, or `default`, and one
naming another refuses the configuration.

### Two layers

The host's configuration is two files read as one. `config.toml` is
the managed layer, written by whoever manages the host.
`config.local.toml` beside it is the local layer, yours or a control
plane's. flume reads it over the managed one key by key at each
command: a key it sets replaces the managed one's, and an agents
table's `mode` table is taken whole. flume writes neither file.

The local layer sets only what runs the host's work from hour to hour:

- a stream's `max_agents`, `priority`, `session` and `multiplexer`, the
  `session` it names for a kind or a kind's stage, and its labels'
  `owed` and `reserved`;
- each selector's `stream` and `label`, a local selector's replacing
  those of the managed selector of the same match and one of a new match
  added ([the local layer's selectors](/reference/configuration/#the-local-layers-selectors));
- every agents table of the host's, `[agents]`,
  `[agents.streams.<stream>]`, `[kinds.<kind>.agents]`,
  `[repositories."<repository>".agents]` and
  `[repositories."<repository>".kinds.<kind>.agents]`, with their stages'.
  Each setting of one is a key of its own, and so is each of a
  program's own settings and each program's `file`. So the local layer
  replaces one own setting, or names another file, and keeps the
  managed layer's other keys.

The accounts, the pools, a stream's `pool`, `view`, `terminal_app` and
`title`, and `[host]` are the managed layer's alone. A local
file that sets any of them, or that is not TOML, is not taken at all.
flume then reads the managed layer alone, and says so at the top of
status until you mend the file:

```text
The host's local layer is not taken: flume runs by the managed layer alone until /home/you/.config/flume/config.local.toml is right
  Line 3, streams.work.max_agnts: [streams.work] max_agnts is no key of Flume's: the closest is max_agents
```

A command that starts an agent, or lets a waiting stage start one, says
the same on its error stream. A value that could be a secret is given as
`<set>`. The local layer may name a stream the managed one
does not, and that stream's places take `[host] pool`.

The managed layer may pin a key the local layer could set, by `pin`
under `[host]`:

```toml
# config.toml
[host]
pin = ["streams.work.max_agents"]

[streams.work]
max_agents = 6
pool = "work"
```

```toml
# config.local.toml
[streams.work]
max_agents = 3
priority = 30
```

The local priority is taken, and `work` ranks at 30. Its agents are
passed over, so `work` keeps six, and status names the key with its
pin. A pin names a key or a table of keys, as `"streams.work"` does,
or `"selectors"`, which passes over every local selector. A pin that
names none of them makes the managed file refuse. Status gives
every value of the configuration with the layer it came from, and an
account's variables by name and `<set>`.

## In the repository

A repository gives settings in its `.config/flume.toml`, in the kind's
own declaration or, for a kind it does not declare, in a table that
holds only `agents`:

```toml
[kinds.change.agents.stages.verify]
model = "opus"
instructions = "Check every scenario of the change's specs, not only its tasks."
```

A declaration gives no environment: an `env` in any agents table of a
repository's file or a launch's declaration refuses the launch, naming
the field. What a host's agents run under is that host's to say. A
`keep_open`, a `hibernate_after` or a `drive_variables` refuses the
launch the same way
([how long an agent is kept open](#how-long-an-agent-is-kept-open),
[the place's drive](#the-places-drive)).

The repository's `[agents]`, flume's own table beside `[profiles]` and
no part of any kind, gives settings to every agent of every kind the
repository runs, its own kinds and flume's:

```toml
[agents]
model = "sonnet"

[kinds.change.agents.stages.verify]
model = "opus"
```

Here every agent working in the repository runs on sonnet but a
change's verify, which runs on opus, since the repository's table for a
kind comes before its table for every kind. `[agents]` gives `program`,
`model`, `effort`, `instructions`, `mode`, `memories`, `programs` and the
four lists of [what a session holds](#what-a-session-holds), and comes before a kind
the repository declares, as the repository's layer comes before the
kind's. A repository whose own kind should differ on a key leaves the
key out of `[agents]` and gives it in each kind's table. A `stages`, a
`streams`, an `env`, a `keep_open`, a `hibernate_after`, a
`drive_variables` or a `beside` in `[agents]` refuses the launch, naming
the field. A launch's declaration is not read for it.

## How long an agent is kept open

`keep_open` is how long an agent that stops short needing an answer is
kept open for it ([the agent kept
open](/guides/callers-and-waits/#the-agent-kept-open)). An answer
within that time goes into the session of the agent that asked, which
keeps what it had read and its prompt cache, and its stage carries on
there. Past it, flume ends the agent, freeing its room and its account,
and a later answer starts a fresh agent with the question and the
answer. flume's own hour is about as long as an account's prompt cache
lives.

In the host's files it is a whole number and one unit, `s`, `m`, `h`,
`d` or `w`, as `90s`, `10m` or `2h`
([lengths of time](/reference/configuration/#the-hosts-configuration));
at a launch, `<n>`, `<n>s`, `<n>m` or `<n>h`. `0s`
keeps no agent open: the first settle after its stop-short lets it go,
and flume ends it once quiet. Only the launch and the host's agents
tables give it, a stage's own first in each, as for every other
setting:

```toml
[agents.streams.work]
keep_open = "10m"

[kinds.change.agents.stages.verify]
keep_open = "2h"
```

Here every agent in the `work` stream is kept open ten minutes, but a
change's verify two hours, since the host's table for a kind comes
before its table for a stream. Every other agent gets flume's hour.

What an asking agent holds while it is kept open is the host's: the
host's room, its stream's and its account's, traded against how long
the account's prompt cache lives. Every host that runs a repository
shares its file, and a kind travels between hosts, so neither can know
it. A `keep_open` in any agents table of a repository's
`.config/flume.toml` or of a kind's declaration refuses the launch,
naming the table and the field, as
`kinds.change.agents.keep_open: how long an agent is kept open for an
answer is the host's or the launch's to give, and no declaration gives
one`.

It is one time for every program and passed to none, so a table of
programs refuses the host's configuration, or the launch, naming the
table and `keep_open`. Each start resolves it and keeps it, so a host
that changes `keep_open` changes it from the next start on. Status
gives it with its layer, as `keep_open = 1h (from default)`.

An agent is kept open only where its multiplexer can type words into a
running agent: under herdr, and never under the printed command
([places and herdr](/guides/places-and-herdr/#an-agent-kept-open)).

Where the stage's kind hibernates it, an agent kept open whose time
passes is hibernated rather than let go: flume ends it once quiet and
keeps its session, and its answer, by a message or a retry with words,
resumes that session with the question and the answer
([`flume hibernate` and `resume`](/reference/commands/#flume-hibernate-and-resume)).

## How long a conversation idles

`hibernate_after` is how long a conversation whose kind hibernates it
may be quiet before flume hibernates it. Its quiet runs from flume's
first reading of it quiet, asking no one, with no work of its own
running and no message being handed to it, and starts again whenever
a reading finds otherwise, and at the settle its own quiet starts, since
a turn ended then. Once it has been quiet that long, a settle ends the
agent and keeps its session, freeing the host's room and the account.
A message, `flume resume` or an answer resumes it in its own session,
which carries what it had read. flume's own hour is about as long as an
account's prompt cache lives, past which a resumed session pays the
same as a fresh one.

It is written as `keep_open` is, `0s` hibernating no conversation
on its idling, and only the launch and the host's agents tables give
it, a stage's own first in each, as `keep_open`:

```toml
[kinds.research.agents]
hibernate_after = "20m"
```

A `hibernate_after` in any agents table of a repository's
`.config/flume.toml` or of a kind's declaration refuses the launch,
naming the table and the field. It is one time for every program, and
a table of programs refuses the host's configuration or the launch.
Each start resolves it and keeps it, a resume's among them, and status
gives it with its layer, as `hibernates once idle 1h (from default)`.

## The place's drive

Each place keeps the drive its launch named, or `local`. A tool an
agent runs may read its drive from a variable of its environment, and
then reads that drive's records only where the variable holds the
place's drive. An account's `env` cannot give it, since an account
serves the places of every drive. The host names the variables instead,
by `drive_variables`, and flume sets each, at each start, to the id of
the place's drive:

```toml
[agents]
drive_variables = ["TOOL_DRIVE"]
```

Here every agent on the host starts with `TOOL_DRIVE` set to its
place's drive: `drv-a` for a place launched in the drive `drv-a`, and
`local` for a place of `local`, under an account or under no pool
alike. flume names no tool's variable of its own and sets none where no
layer gives `drive_variables`, so you name each variable your tools
read.

Only the host's agents tables give it, a stage's own first in each, and
the list is taken whole from the first table that gives it, so
`drive_variables = []` in a nearer table gives none where a farther one
gives some. A repository's `.config/flume.toml`, a kind's declaration
and a launch's `--agent` that give it refuse the launch, naming the
field. A name that is not a variable's, a name given twice, and a name
flume or the terminal sets for every agent, one that starts `FLUME_`,
and `PATH`, `SHELL`, `OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT`,
refuse the host's configuration, naming the table, the key and the
name. An account whose `env` gives one of the names refuses the stage
at its start, naming the variable, the account, the stage and the
layer, until a retry after you mend one or the other
([what refuses](/reference/configuration/#what-refuses)).

Each start resolves it and keeps it. Status gives it with its layer, as
`drive_variables = ["TOOL_DRIVE"] (from host)`, beside the place's
drive, and never among the account's variables.

## The model

`model` names the model the agent runs on, in its program's own name,
passed as written: flume maps no name from one program to another.
Claude Code takes every name, passed as `--model <name>`. Where no
layer gives a model, flume passes none, and the program takes its own
([nothing given, nothing passed](#nothing-given-nothing-passed)).

A layer may give a table of programs instead, each entry a model in
that program's own name, so a host whose agents run more than one
program gives each its own:

```toml
[kinds.change.agents]
model = { claude = "opus", codex = "gpt-5.5" }
```

The table is taken whole from its layer, and the agent's entry is its
program's: a `claude` agent here runs on `opus`. A table that names no
entry for the agent's program refuses the stage, naming the table as
written, the program, the stage and the layer: the model never passes
to a later layer.

```text
the stage `code`'s model `{ codex = "gpt-5.5" }`, from the layer `host-kind`, names no entry for `claude`
```

A table that names no program, an entry that is not a string, or any
other value refuses its table, naming it and `model`. A model given for
a program whose profile names no way to give one refuses, naming the
program.

`flume status` gives the model on the agent's line with the layer it
came from, and for a table the entry its agent took and the name
passed:

```text
  agent flume:f5f5e14159a8:change--csv-export:code:1 (claude): working, on the model { claude = "opus", codex = "gpt-5.5" } (from host-kind), the entry claude, passed as opus
```

## The effort

`effort` says how hard the agent's model works on each turn. It is one
word, its program's own, or a table of programs as a model's is
([the model](#the-model)), given in any layer beside the model and
taken whole from the first layer that gives it, a stage's own before
every stage's. The agent's entry of a table is its program's, and a
table that names no entry for it refuses the stage, naming the table,
the program, the stage and the layer. flume has no scale of its own and
maps no word from one program to another. A number, a table that names
no program, an entry that is not a string, or any other value refuses
its table, naming it and `effort`.

Claude Code takes the five words of the release flume pins, `low`,
`medium`, `high`, `xhigh` and `max`, each passed as `--effort <word>`.
Its agent profile refuses every other word, `med` and `ultracode` among
them, which Claude Code reads as other words. Claude Code itself starts
at its default with a warning on a word it does not know. So a word
flume passed unchecked could run an agent at a level other than the one
status names.

### A kind's effort and a launch's

A repository's kind runs every stage at `xhigh`:

```toml
# the repository's .config/flume.toml
[kinds.bump.agents]
effort = "xhigh"
```

Its launch gives the review `max`:

```sh
flume launch --kind bump --name parser --brief "Bump the parser." \
  --agent review.effort=max
```

The code stage's agent starts with `--effort xhigh`, status naming
`kind` as where it came from. The review's starts with `--effort max`,
from `launch`, since the launch comes before the kind. A host that
gives an effort in its own tables has the last word over both, as it
has over a model.

### Give it in the layers, not the account

Claude Code reads `CLAUDE_CODE_EFFORT_LEVEL` from its environment over
`--effort`. An account whose `env` sets it runs every agent under that
account at its level, whatever the layers give. flume neither refuses
nor removes it, since an account's environment is the account's to
give. Status says on the agent's line that the account's variable
outranks the effort passed, naming the variable and never its value.

Give an agent's effort in flume's layers, beside its model, rather than
in an account's `env`. One table then says both, a stage or a stream
can differ from the rest, and status names the layer each came from.

Claude Code's own `effortLevel` setting is the effort's too. A layer's
`settings` that writes it is refused, and a named file's is left out,
each naming flume's `effort` as its owner ([keys another setting
owns](#keys-another-setting-owns)). `effortLevel` takes no `max`, while
`--effort` takes all five. `maxEffortLevel` stays Claude Code's own: it
caps flume's effort as it caps a person's pick. The model caps it too:
Claude Code runs `xhigh` or `max` at `high` on a model that offers
neither, and status names the word passed.

### No effort

Where no layer gives an effort, flume passes none. Claude Code then runs
at the `effortLevel` of the settings it reads ([nothing given, nothing
passed](#nothing-given-nothing-passed)), else at the model's default.

### When an effort refuses

A launch is refused, before it makes anything, where a stage's agent
resolves to a word its profile does not take. The refusal names the
stage, the effort as written, its layer and the program, and then the
words the program takes:

```text
the stage `code`'s effort `med`, from the layer `host-kind`, cannot run on `claude`: `med` is no effort claude takes: low, medium, high, xhigh or max
```

A host's table changed after the launch leaves the stage refused at its
next start in the same words, starting no agent until a retry. Every
other program's agent profile names no way to give an effort until its
way is built and checked against the release flume pins, so an effort
for a stage that runs one refuses it, naming the program.

Status gives the effort on the agent's line with the layer it came
from, and for a table the entry its agent took: `at the effort { claude
= "xhigh" } (from kind), the entry claude, passed as xhigh`.

## The mode

`mode` says how far a stage's agent may act in its place without asking
a person. It is one of flume's four modes, which mean the same on every
program:

| Mode | The agent |
|---|---|
| `plan` | reads the place and changes nothing in it |
| `ask` | reads without asking, and asks a person before each change to a file and each command that is not a read |
| `edits` | changes files in its place without asking, and asks before any command that reaches beyond them |
| `full` | acts without asking |

Each program's agent profile maps each mode to the one setting of its
program that means it, never a wider or a narrower one, and refuses a
mode its program has no setting for. Claude Code's are its
`--permission-mode` choices:

| Mode | Passed to Claude Code as |
|---|---|
| `plan` | `--permission-mode plan` |
| `ask` | `--permission-mode manual` |
| `edits` | `--permission-mode acceptEdits` |
| `full` | `--permission-mode bypassPermissions` |

`plan` suits a conversation, whose agent plans with you and asks in its
pane to leave plan mode, which you answer there. A launch that gives
`plan` to any other stage is refused, naming the stage and its
deliverable, since an agent in plan mode could not write it.

### A host's mode over a repository's

A host that sets its agents' reach states the mode in its own layers,
which come before a repository's and a kind's. This host runs every fix
in `edits`, whatever a repository asks:

```toml
# the host's ~/.config/flume/config.toml
[kinds.fix.agents]
mode = "edits"
```

```toml
# the repository's .config/flume.toml
[kinds.fix.agents]
mode = "full"
```

A fix's agent here starts in `edits`, passed to Claude Code as
`--permission-mode acceptEdits`, and status names `host-kind` as where
its mode came from.

### A program's own value

In place of one of the four, a layer may give a table of programs, each
entry one of the four or a value of that program's own:

```toml
[kinds.review.agents]
mode = { claude = "auto" }
```

The table is taken whole from its layer, and the agent's entry is its
program's. A program the table names no entry for refuses the stage:
the mode never passes to a later layer. Claude Code's own values are the
`--permission-mode` choices of the release flume pins: `acceptEdits`,
`auto`, `bypassPermissions`, `manual`, `dontAsk` and `plan`, each passed
as written. A program's own value given bare, as `mode = "auto"`, is
refused where it is read, naming it: give it under its program's name.

### flume's own kinds

The newest versions of flume's own kinds, `change@4` to `change@15`,
`chore@2` to `chore@4` and `fix@2` to `fix@4`, give each stage's agent `full`
in the kind's layer, the last of the eight. So an agent of a bare
`change`, `chore` or `fix` acts without asking wherever no other layer gives a mode, passed to Claude Code as
`--permission-mode bypassPermissions`. A host that wants their agents to
reach less states the mode in its own layers, which come first:

```toml
# the host's ~/.config/flume/config.toml
[agents]
mode = "edits"
```

Claude Code warns before an account's first session in
`bypassPermissions`, and flume never answers that warning
([what a mode leaves to you](#what-a-mode-leaves-to-you)): accept it
once for each account before these kinds run. Their earlier versions,
`change@1` to `change@3`, `chore@1` and `fix@1`, give no mode, and a
launch or a lock that names one runs it so.

A person's own words for every agent, a way of working each agent
follows whatever its kind, go in the host's `[agents] instructions`,
never in a table for one kind. flume's own kinds declare no label, so a
host that wants one for them gives it ([labels](#labels)).

### No mode

Where no layer gives a mode, flume passes none, and the program begins in
its own ([nothing given, nothing passed](#nothing-given-nothing-passed)).
The newest of flume's own kinds give `full` ([flume's own
kinds](#flumes-own-kinds)).

### What refuses

A launch is refused where a stage's agent resolves to a mode its
profile cannot run, or to a table that names no entry for its program.
The refusal names the mode as written, the program, the stage and the
layer.
A host's table changed after the launch leaves the stage refused at its
start in the same words, starting no agent until a retry.

### What a mode leaves to you

flume answers no question an agent puts, in any mode. An agent in `ask`
or `edits` that asks a person waits asking until someone answers it in
its pane, and status says it is asking, so keep those modes for work
someone watches. Claude Code warns before an account's first session in
`bypassPermissions`, and flume never answers that warning either:
accept it once yourself under the account, as
`CLAUDE_CONFIG_DIR=~/.claude-work-1 claude --permission-mode
bypassPermissions`, before its agents run `full`.

## What a session holds

Each skill, tool and server in a session costs its agent part of its
context before it reads its brief. So a session holds what is named for
its work and no more. Four lists name it, in any agents table of a kind
or a repository:

| List | What it names |
|---|---|
| `skills` | skills and commands of the repository, by their names, and of a plugin, as `<plugin>:<name>` |
| `tools` | what the agent may do, by flume's own words |
| `subagents` | sub-agents of the repository, of a plugin as `<plugin>:<name>`, and of the agent's program |
| `plugins` | plugins, by their names |

The words of `tools` are `shell`, `wait`, `skill`, `read`, `edit`,
`write`, `search` and `fetch`. Every stage has the first six, named or
not, so a stage that searches the web names `search` alone. Each agent's
profile maps a word to its program's tools, so a kind runs under any
program. A word that is none of these refuses the declaration. The refusal
names the closest word, and the release of the agent's program that the
list is made for. A server's tool is not named here: an agent has each
tool of the servers that it is given.

### How the lists add up

The lists add up, where every other setting is taken whole from one
layer. A session holds each name that its kind's tables give for its
stage, then each that the repository's give, each once. Take a kind that
gives its code stage two skills:

```toml
# the kind's declaration
[[kinds.port.stages]]
name = "code"
prompt = "prompts/code.md"
deliverables = ["commits"]
agents = [{ skills = ["writing-tests", "review:checklist"], tools = ["fetch"] }]
```

The repository it runs in adds one skill and one plugin for every kind:

```toml
# .config/flume.toml
[agents]
skills = ["house-style"]
plugins = ["review"]
```

The code agent there starts with `writing-tests`, `review:checklist`,
`house-style`, the plugin `review`, the six tools and `fetch`.

A repository also brings, unasked, the plugin of each tool it binds,
such as its merge queue's. A plugin gives a session its hooks, and of its
skills and sub-agents only the named ones. The servers are flume's own
and those of the repository's `.mcp.json`; where both name one, flume's
stands.

The host and a launch give none of the four, since the stage and the
repository know the work: a host's table that gives one refuses the file,
and `--agent skills=<value>` refuses the launch.

### The plugin that comes with a source

A source of context can name the plugin that comes with it, such as the
one of the tool that keeps the repository's rules:

```toml
[context.handbook]
run = ["handbook", "print"]
plugin = "handbook"
```

A stage whose [context](/guides/kinds/#what-a-stage-starts-with) asks that
source starts with the plugin. Every other stage starts without it, its
hooks and its skills, even where `[agents]` names it. flume reads the
table at the repository's default branch at each start.

### What is not there

The host says where each plugin stands, in
[`[plugins]`](/reference/configuration/#plugins). A plugin found neither
there nor among the account's own refuses the stage before anything
opens, since its hooks may guard the work. A skill or a sub-agent that is
not there stops nothing: the agent starts without it, and status names it
with where flume looked.

Claude Code is the one program flume gives a list. Any other starts as
it does by itself, and status names each thing that was not passed.
[What a listed start gives Claude Code](/guides/claude-code/#a-session-that-holds-its-list)
says how it is done.

### Its person's own setup

A host whose agents should keep their person's skills, plugins, servers
and settings says so once, for every agent:

```toml
[agents]
servers = "account"
```

flume then gives no list. `"listed"` is the default, and no other table
takes the key.

## Memories

Some agent programs save notes in one session and read them in the next.
`memories` says whether flume's agents do:

| Value | What the session does |
|---|---|
| `"off"`, the default | it reads none of its program's notes and saves none; those on disk stay |
| `"program"` | it reads and saves them as its program does |

Off, each agent works from its brief and the repository alone, so two
runs of one brief start from the same words. It resolves by itself
through the eight layers, as a model does, whatever `servers` says. A
host may keep it off but for one kind, whose agent answers the same
people every day:

```toml
[kinds.desk.agents]
memories = "program"
```

| Program | What `memories` does |
|---|---|
| Claude Code | turns its auto memory on or off |
| Codex | turns its memories on or off |
| any other program | nothing: flume knows no way to turn its notes on or off, and status says so |

Claude Code's own `autoMemoryEnabled` is `memories`'s: a table that
writes it is refused with the line to write in its place.

## A program's own settings

An agent program has settings of its own beyond the six flume gives,
such as Claude Code's status line, its renderer, its hooks and its
tools' permissions. Every layer may give them, under `programs`, a
table of programs. Each entry is named for a program, and gives that
program's `file`, a settings file in the program's own words, its
`settings`, keys as the program spells them, or both:

```toml
[agents.programs.claude]
file = "~/.config/agent-launcher/claude-settings.json"

[agents.programs.claude.settings]
tui = "fullscreen"
statusLine = { type = "command", command = "~/.config/flume/status-line.sh" }
```

Any other key of an entry refuses its table, naming the key and saying
a program's own settings go under `settings`. A program's keys sit one
level down, so none collides with `file`. A program's name is the last
part of the path a stage's `program` names, `claude` for Claude Code.
Only the entry for the agent's program reaches the agent, so an entry
for another program never reaches Claude Code, and flume translates
nothing from one program's words to another's.

TOML's strings, numbers, booleans, arrays and tables are held as JSON.
A TOML date or time refuses its table, naming the key: give it as a
string.

### A file a layer names

`file` names a file whose top level is a table of the program's
settings, read as JSON where its name ends `.json` and as TOML where it
ends `.toml`. Its keys lie beneath the entry's `settings`: a key
`settings` gives is taken from `settings`, and every other key as the
file gives it. A file that cannot be read, does not parse or holds no
table at its top, and a name that ends in neither, refuse its table,
naming the file.

So a host hands its agents the file its people's sessions get, with a
status line of its own over the file's:

```toml
[agents.programs.claude]
file = "~/.config/agent-launcher/claude-settings.json"
settings = { statusLine = { type = "command", command = "~/.config/flume/status-line.sh" } }
```

where the file gives:

```json
{
  "tui": "fullscreen",
  "statusLine": { "type": "command", "command": "~/.config/agent-launcher/status-line.sh" },
  "hooks": { "Notification": [{ "hooks": [{ "type": "command", "command": "notify-send 'Claude Code'" }] }] },
  "env": { "EDITOR": "hx" },
  "permissions": { "allow": ["Bash(git log:*)"], "defaultMode": "bypassPermissions" },
  "skipDangerousModePermissionPrompt": true
}
```

Every agent on this host gets `tui`, `hooks` and `permissions` from the
file, and `statusLine` from `settings`. It gets `permissions` without
its `defaultMode`, and no `env` or `skipDangerousModePermissionPrompt`,
since other settings own those ([keys another setting
owns](#keys-another-setting-owns)). flume never passes a named file to
its program as it stands: it passes the keys the layers resolved, in a
file of the start's own.

Within a layer that names stages, a stage's table, its `settings` over
its file, comes before the table for every stage, its `settings` over
its file. In a repository's two layers, a kind's table comes before the
table for every kind. So a stage's file comes before every stage's
inline keys.

### Where a file is read

| Layer | `file` names | When it is read |
|---|---|---|
| the host's, each of its tables | a file on the host: absolute, under `~/` as your home, or relative to the configuration's own folder, `~/.config/flume/` | with the host's configuration, at each start |
| the repository's, for one kind and for every kind | a file of the repository, relative to `.config/`, the folder of `.config/flume.toml` | at the launch, at the revision the launch read, as a kind's prompts are |
| the kind's declaration | a file beside it, relative to the declaration's own folder | at the launch, as its prompts are: at the revision for a repository's kind, from disk for a launch's |
| the launch | a file on the host, relative to the command's working directory, or absolute | at the launch |

A repository's or a kind's file outside its repository, by `..`, an
absolute path or a link, refuses the launch. flume reads no `$VAR` in a
path. A file read at the launch is kept as read, so a commit that
changes it reaches the next launch, never a place already running. A
host's file is read again at each start, so a host that changes the
file its people get changes its next agent's.

**A file that moves.** A host's file may be a link, which flume reads
where it leads. Where the file a host's people get moves, as one a
system's rebuild writes at a new path each time, name a link at a path
that stays. Have whatever writes the file point the link at it.
Each start then reads the file the link names at that start.

### Key by key

Each top-level key of a program's settings is one setting, taken whole
from the first layer that gives it, and within a layer from its
`settings` before its file. flume never merges two layers' values of
one key. With the host above, a stream's table:

```toml
[agents.streams.personal.programs.claude.settings]
statusLine = { type = "command", command = "~/.config/flume/status-line-personal.sh" }
tui = "default"
```

gives an agent in `personal` the stream's `statusLine` and `tui`, and
the file's `hooks` and `permissions`. An agent of any other stream gets
the file's `tui` and the host's status line.

A layer that changes part of a key's value restates the whole key. A
stream that keeps the file's permissions and allows one more command
gives `permissions` whole:

```toml
[agents.streams.personal.programs.claude.settings]
permissions = { allow = ["Bash(git log:*)", "Bash(cargo test:*)"] }
```

No layer removes a key a layer beneath gives, since TOML has no null:
a layer replaces it. A host that names its people's file and wants none
of its hooks for its agents gives an empty table, which replaces the
file's `hooks` whole:

```toml
[agents.programs.claude]
file = "~/.config/agent-launcher/claude-settings.json"
settings = { hooks = {} }
```

### Nothing given, nothing passed

Where no layer gives the agent's program a key, flume passes none, and
what the program reads by itself decides. A session of Claude Code that
[holds its list](/guides/claude-code/#a-session-that-holds-its-list)
reads the repository's settings and none of the account's but [what flume
carries](/guides/claude-code/#what-an-accounts-settings-still-give). With
[its person's own setup](#its-persons-own-setup), and in every other
program, the account's configuration decides as well. Whatever the layers
give, flume passes Claude Code `crossSessionInbound` as `accept`, so [a
notice](/guides/claude-code/#how-a-notice-gets-in) needs no approval, and
the switch of its [auto memory](/guides/claude-code/#auto-memory).

Where the layers give keys, the program lays them over the settings that
it reads by itself.
Claude Code takes them by `--settings <file>`: flume writes the agent's
resolved keys and flume's own as one JSON object to `own-settings.json`,
in the start's own folder, readable by your user alone, and names it
([the Claude Code
plugin](/guides/claude-code/#the-plugin-flume-hands-its-agents)).
Claude Code reads that file after every other settings file and merges it
over them. A key flume passes replaces a
value beneath it, merges into a table beneath it key by key, and joins
a list beneath it with the duplicates dropped.

### Keys another setting owns

Claude Code's agent profile reserves the keys of its settings that
another of flume's settings, the account or a person owns:

| Key | Owned by |
|---|---|
| `env` | the account's `env`, which is an agent's whole environment ([the environment](#the-environment)) |
| `model` | flume's `model` |
| `effortLevel` | flume's `effort` ([the effort](#the-effort)) |
| `permissions.defaultMode` | flume's `mode` ([the mode](#the-mode)) |
| `apiKeyHelper`, `awsAuthRefresh`, `awsCredentialExport`, `gcpAuthRefresh`, `otelHeadersHelper`, `forceLoginMethod`, `forceLoginOrgUUID` | the account's sign-in |
| `disableAllHooks` | flume's plugin, whose hooks say an agent started and received its prompt |
| `skipDangerousModePermissionPrompt`, `skipAutoPermissionPrompt` | a person, who alone accepts the warning each records |
| `crossSessionInbound` | flume's notices, which every start lets in by it ([how a notice gets in](/guides/claude-code/#how-a-notice-gets-in)) |
| `enableAllProjectMcpServers`, `enabledMcpjsonServers`, `disabledMcpjsonServers`, `allowedMcpServers`, `deniedMcpServers`, `skillOverrides`, `disableBundledSkills`, `enabledPlugins` | the list of what a session holds |
| `autoMemoryEnabled` | flume's `memories`: write `memories = "off"` in `[agents]` for `false`, and `memories = "program"` for `true` |

flume treats a reserved key one of two ways:

- **Written in a table's `settings`** or given at the launch, it refuses
  the launch, or at a later start the stage, naming the key, the
  program, the layer and its owner. Give it in the setting that owns it.
- **Given by a named file**, it is left out, unread, and status names it
  with its file, its layer and its owner. flume takes
  `permissions.defaultMode` out of `permissions` and keeps the rest of
  `permissions` as the file gives it. So a people's file that gives an
  environment, a mode and an acceptance can still be named whole.

The environment a people's file gives reaches an agent only through
its account's `env`, where status names each variable and never its
value. Every other key is taken as written, `statusLine`, `tui`,
`hooks` and `attribution` among them. A hook a layer gives runs beside
the hooks of flume's plugin. So a
hook that denies a tool or blocks a stop does so in flume's agents too.

### No credential

A credential goes in the account's `env`, where status names it and
never shows it, and the program reads it from its environment. flume
checks every string of a program's own settings, at any depth, inline
or from a file, once the reserved keys are out of the files and before
anything holds it. It refuses a string, naming its key's path, its
layer and its file and never its value, that:

- opens with a token's prefix, such as `ghp_`, `github_pat_`, `glpat-`,
  `sk-`, `xoxb-`, `AKIA` or `hf_`, followed by sixteen or more letters,
  digits, `_` or `-`;
- holds a private key's opening, `-----BEGIN` and `PRIVATE KEY-----`;
- is a JSON web token;
- holds, outside any `$VAR` or `${VAR}`, a run of 32 or more letters,
  digits, `_` and `-` that mixes upper case, lower case and digits, where
  a whole `sha256-`, `sha384-` or `sha512-` hash and the date and time that
  opens a name, `20261225T070447Z-`, are not counted;
- is the value of a key named as a secret, such as `token`, `secret`,
  `password`, `apiKey` or `Authorization`, and is not empty and names
  no variable.

So `headers = { Authorization = "Bearer ${API_TOKEN}" }` is taken as
written, and the program, or the shell it runs a command in, reads the
variable, while `Bearer abc` there is refused. flume reads no `~` and
no `$VAR` inside a value. The check reads shapes: a short password of
no known shape passes it, so keep every credential in the account's
`env`. A long identifier mixing cases and digits in a command is
refused too. Move it into a script the command runs.

### Other programs

Claude Code's is the one agent profile that takes a program's own
settings. Every other program's profile refuses them until its way of
taking them is built and checked against the release flume pins. A
stage that runs another program with own settings for it is refused,
naming the program and the key. An entry for a program no stage runs
refuses nothing but a value shaped as a credential, and reaches no
agent.

### Refusals

The launch checks every layer's own settings before it makes anything,
and refuses whole, where:

- a table or a file cannot be read: the host's configuration then
  refuses every launch and start, and a repository's or a launch's
  declaration cannot be read;
- a table's `settings` or the launch gives a reserved key;
- a string is shaped as a credential;
- the agent's profile cannot take the keys resolved for its program.

At each later start, flume checks the host's tables and files as they
stand then. One changed after the launch leaves the stage refused in
the same words, starting no agent until a retry. Each refusal names the
key, the program, the stage or the table, the layer and the file it
came from, and never a value:

```text
`programs.claude.settings.apiKeyHelper`, which the layer `host` gives for every agent, is a key `claude`'s agent profile reserves for the account's sign-in: it is given there, and never among a program's own settings
```

### What status gives

Status gives each of the current agent's own settings as
`programs.<program>.settings.<key>`, with its layer and the file it
came from. A value too long for its line prints as `{…}` or `[…]`, and
the JSON form gives it whole. Under them it names each file a layer
named for the agent's program, with the keys left out of it and their
owners. Then it says how the profile passed the settings, and that the
program does not read them back. A fix in `work` on the host above,
whose `work` stream gives its own status line, reads:

```text
  agent flume:f5f5e14159a8:fix--the-parser-reads-tabs:code:1 (claude) on the account work-1 of work (from the strategy): working
    in the session work, the stream's name
    env.CLAUDE_CONFIG_DIR = <set> (from account)
    keep_open = 1h (from default)
    program = claude (from default)
    programs.claude.settings.hooks = {…} (from host, the file /home/you/.config/agent-launcher/claude-settings.json)
    programs.claude.settings.permissions = {…} (from host, the file /home/you/.config/agent-launcher/claude-settings.json)
    programs.claude.settings.statusLine = {…} (from host-stream)
    programs.claude.settings.tui = "fullscreen" (from host, the file /home/you/.config/agent-launcher/claude-settings.json)
    the file /home/you/.config/agent-launcher/claude-settings.json (from host)
      env left out, owned by the account's `env`
      permissions.defaultMode left out, owned by flume's `mode`
      skipDangerousModePermissionPrompt left out, owned by a person, who alone accepts the warning it records
    own settings passed as --settings /home/you/.local/state/flume/places/home%you%.local%share%flume%places%f5f5e14159a8%fix--the-parser-reads-tabs/claude/flume:f5f5e14159a8:fix--the-parser-reads-tabs:code:1/own-settings.json
    own settings not read back
```

An agent no layer gives its program's own settings shows none of these
lines.

Status also gives what the session was started with, each name with the
layer it came from, and each name that was not got:

```text
    skills: writing-tests (from kind), house-style (from repository)
    tools: shell (from default), wait (from default), skill (from default), read (from default), edit (from default), write (from default), fetch (from kind)
    plugins: review (from repository)
    servers: flume (from default)
    the skill review:checklist (from kind): not found in the repository's .claude, the plugin flume, the plugin review
```

### What a commit says about who made it

Claude Code adds a `Co-Authored-By` trailer to each commit it makes and
a `Generated with Claude Code` line to each pull request it writes,
unless its `attribution` setting says otherwise. Some projects refuse a
pull request that carries such a line. `attribution` is one of Claude
Code's own settings, given, checked and passed as every other is.

A host whose fork of another project must carry no tagline says so for
every kind and every stage run there, in its table for the repository:

```toml
[repositories."acme/upstream-fork".agents.programs.claude.settings]
attribution = { commit = "", pr = "", sessionUrl = false }
```

A repository of the host's own that wants its own words gives them in
its `.config/flume.toml`, for every kind run in it, and the words
travel with it to every host that runs it:

```toml
[agents.programs.claude.settings]
attribution = { commit = "Assisted-by: Claude Code", pr = "" }
```

A repository that neither names keeps its account's attribution:
Claude Code writes what the account's `settings.json` says, else its
own lines. Status names `programs.claude.settings.attribution` with
`host-repository` for the fork and `repository` for the repository
that gives its own.

**Why a fork's word is the host's.** A fork's own `.config/flume.toml`
would travel in the pull request the other project reviews. The host's
table for the repository says it on the host alone. Of the host's
tables, only its table for one of that repository's kinds comes first,
so the fork carries no tagline whatever the host gives every agent. A
repository's own `[agents]` stands only where no host table gives
`attribution`.

**Why both texts.** `attribution` is taken whole, and Claude Code fills
a text it leaves out with its own. `attribution = { commit = "" }`
alone hides the commit's trailer and leaves the pull request's line to
the account's settings or Claude Code's own. Give both texts empty for
none, and `sessionUrl = false`, which keeps a session started from the
web or by Remote Control from adding its link. Claude Code 2.1.322 also
reads `attribution = false` as all three, but earlier releases refuse
it, so give the table.

**What no layer gives.** A commit's signature, its author and its
committer are the host's git's: git signs a commit and names its
author as the host's git configuration says. What the merge queue
writes when it lands the work is the merge queue's own.

## Streams

A host runs its places in streams. Each stream has its own bound on
agents running, its own priority and its own pool of accounts, all
under the host's bound. The stream `default` always stands: it holds
every place nothing names a stream for, under the host's bound alone
unless a `[streams.default]` table gives it one of its own.

```toml
[host]
max_agents = 8

[streams.work]
max_agents = 5
priority = 10
pool = "work"

[streams.personal]
max_agents = 3
pool = "personal"

[pools.work]
strategy = "fill-first"
accounts = [
  { name = "work-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-1" }, max_agents = 4 },
  { name = "work-2", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-2" } },
]

[pools.personal]
strategy = "least-busy"
accounts = [{ name = "personal", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-personal" } }]

[[selectors]]
match = { repository = "acme/acme" }
stream = "work"
```

This host runs acme's places in `work`, up to five of its eight agents,
ahead of `personal`'s. They run on work-1 until it runs four, is spent
or is past ninety percent of a window its reading gives, and then on
work-2.

### A place's stream

A place's stream is taken at its launch, and no other place's record
chooses it ([flume keeps no affinity](#flume-keeps-no-affinity)). It
comes from the first of these, and only a live control's move, the last
row, changes it after:

| Source | Status names it |
|---|---|
| `flume launch --stream <stream>` | `launch` |
| the host's selector for its repository and kind, `match = { repository = "<repository>", kind = "<kind>" }` | `host-repository-kind` |
| the host's selector for its kind, `match = { kind = "<kind>" }` | `host-kind` |
| the host's selector for its repository, `match = { repository = "<repository>" }` | `host-repository` |
| the place's drive's own stream, where an attachment of the host names the drive | `drive` |
| `default` | `default` |
| a live control's move of the place, after its launch | `move` |

The host's selectors are one table, `[[selectors]]`, each a `match` on a
repository, a kind or both that gives a `stream`, a `label` or both
([`[[selectors]]`](/reference/configuration/#selectors)). The first that
gives a stream in the order above is the place's, wherever it stands in
the file, so a kind's selector comes before its repository's. No record
of another place chooses it: a later place of an intent runs where the
launch and the selectors say, whatever stream an earlier one ran in.
A place flume launches for another place takes its stream by the same
order, its launch naming none: a base place's landing fix by the
selectors for its own repository and kind, else its base place's
drive's stream ([its fixes](/guides/merge-queue/#its-fixes)), and a
place for the notes sent on an earlier place's work by those for its
repository and kind, else its drive's
([notes sent from the book](/guides/kinds/#notes-sent-from-the-book)).
Neither takes the stream of the place it serves.

No edit of the selectors moves a place that stands: only a live
control's move does. A member who holds `boomdrive.hosts.manage` for the
place's drive asks it in flume's store, and flume host, which holds the
place, gives the place the stream asked for its later agents
([flume's store](/reference/state/)). Its next stage opens in the new
stream's session and terminal, under the new stream's pool and with its
settings, and a stage of it that waits for room waits in the new
stream's queue, its wait going on. The agent that runs stays in the
session and terminal it opened in, and counts against the new stream,
toward its label's share there, from the move. A move to a stream the
host does not run, or to one that drains for the place's drive, is not
done: the place keeps its stream, and the answer names the stream and
why. A move to the stream the place runs in is done, and changes
nothing.

Status names a stream or a label a selector gave by the selector, its
match as TOML writes it:

```text
  stream work (from the selector { repository = "acme/acme" }), label operation (from the selector { repository = "acme/acme", kind = "deploy" }), intent of /home/you/Code/acme on main
```

and any other by where it came from, `stream personal (from launch)`. A
stream a move gave names the move's control, `stream personal (from the
move ctl-0003)`, and an agent that opened in a stream other than its
place's ends its session's line `opened in the stream work`. Its JSON
form gives each with `from`, the step of the order; `selector`, the
match, which it leaves out where no selector gave it; and `control`, the
id of the live control whose move gave the stream, which it leaves out
where no move did:

```json
{ "name": "work", "from": "host-repository", "selector": { "repository": "acme/acme" } }
```

The stream keeps the selector of its launch until a move gives the place
another stream; the label gives the one it reads now.

Each drive that an attachment of the host names has a stream of its own,
named by the drive's name, else by its id where the drive has no name or
another attached drive has the same name. A host's `[streams.<name>]`
under that name gives the stream its settings. Without one, the stream
takes the host's bound, pool, multiplexer, view and terminal app, runs
at priority zero, and opens its agents in a session named by the stream.
A place of `local` runs in `default`.

A launch whose stream is none of the host's streams is refused, naming the
stream, with nothing made. A role's run runs in its address's stream,
`east` for `east/ops` ([roles and wake](/guides/roles-and-wake/#the-run-that-serves-a-role)).

### The queue across streams

A stage starts only while the host, its stream and an account of its
pool all have room. Waiting stages start by their stream's priority,
then their place's priority, then the order they came to wait. A settle
passes over a stream at its bound, or one whose pool has no usable
account. Its stages keep their order and start first once it has room,
and they never hold the host's room from another stream's stages. flume ends no
agent to make room.

### A stream's sessions

Under herdr, a stream's agents open in herdr sessions of the stream's.
Its own is the one its `session` names, else the one named by the
stream's name. The `default` stream's own is flume's session, `flume`,
unless `[streams.default]` names one. A stream may also name, for a
kind, a session of its own for that kind's agents, and, for one stage
of a kind, one for that stage's agents. So a host keeps a stream's
research apart from the rest of its work:

```toml
[streams.work]
max_agents = 5

[streams.work.kinds.research]
session = "work-design"

[streams.work.kinds.release.stages.review]
session = "work-review"
```

At each start, an agent opens in the first of:

| Where | Status names it |
|---|---|
| beside a pane its settings name, by `beside`, in whatever session that pane is | `beside the pane` |
| the session the launch names, `--agent <stage>.session=<name>` before `--agent session=<name>` | `launch` |
| the session its stream names for its kind's stage | `stream-stage` |
| the session its stream names for its kind | `stream-kind` |
| the stream's own `session` | `stream` |
| the session named by the stream's name | `stream-name` |
| flume's own session, for `default` naming none | `own` |

Here a research place's agents open in `work-design`, a release's
review agent in `work-review`, the release's other agents in `work`,
and every other place's agents in `work`. A kind is named as
`[kinds.<kind>]` names it, whatever source and version it resolves to,
and a stage by its name in that kind. A kind's session takes every
stage of the kind but one its own table names.

These tables are the stream's word, not one of the six layers: no
agents table, repository's file or kind gives a session, and nothing
names one for a repository, a label or a stage of every kind. They are
read at each start, the local layer over the managed one, so a change
takes the next start and an agent stays where it opened. A table for a
kind or a stage the place does not run is ignored. A misspelt kind's
table opens nothing apart, and status, which gives each stream's
sessions with the kinds and stages it names them for, shows the name as
written.

A place whose agents open apart keeps its stream. They count in its
bound and the host's, take its pool's accounts and take their label's
share, wherever they open.

A start that reads one of these tables is refused, its stage waiting
for a retry once the file is mended, where:

- the table holds any key but `session` and, for a kind, `stages`.
  Only the starts of that kind, or that stage, on that stream are
  refused;
- the session it names is one another stream's agents open in by that
  stream's word: its own, or one it names for a kind or a stage. A
  session a stream names apart is that stream's alone, so `flume open`
  finds it in one stream's view. A stream may name its own session for a
  kind.

The refusal names the table's key, or both streams:

```text
streams.work.kinds.research.pool: a stream's table for a kind holds the session its agents open in and its stages' tables alone
```

A stage waiting for room whose table comes to refuse is refused at the
next settle, ahead of the room.

### A stream's multiplexer and view

Beside its session, a stream names the multiplexer its agents run in,
and how `flume open` shows them: its view, its terminal app and its
window's title. Each of the first three is the stream's, else the
host's, else the default:

```toml
[host]
multiplexer = "herdr"
terminal_app = "ghostty"

[streams.work]
session = "office"
title = "Work Agents"

[streams.trial]
multiplexer = "printed"
```

| Key | Neither names one | Status names it |
|---|---|---|
| `multiplexer` | the printed command | `stream`, `host` or `neither` |
| `view` | `terminal`, a window of a terminal app | `stream`, `host` or `neither` |
| `terminal_app` | the printed line, no window | `stream`, `host` or `neither` |
| `title`, on a stream alone | the stream's name | `stream` or `stream-name` |

Here `work`'s agents open in herdr's session `office`, and `flume open
office` opens a Ghostty window titled `Work Agents` on it. `trial`'s
agents run as commands flume prints, while every other stream runs
under herdr. A stream's multiplexer is read at each start, as its
session is, and an agent stays in the one it opened in. No launch,
kind, repository or label names a multiplexer: the stream is where you
try one. The local layer may set a stream's `multiplexer`, as it sets
its `session`; its `view`, `terminal_app` and `title` are the managed
layer's. [Seeing a stream's agents](/guides/places-and-herdr/#seeing-a-streams-agents)
says what each view and terminal app does.

### Labels

A place's label gives it a share of its stream's agents, and nothing
else. A stream says how many of its agents a label is `owed`, and how
many of those are `reserved` for it alone, each a whole number of
agents from 0, 0 where left out:

```toml
[streams.work]
max_agents = 5

[streams.work.labels.operation]
owed = 2
reserved = 1

[streams.work.labels.construction]
owed = 2

[[selectors]]
match = { kind = "fix" }
label = "construction"

[[selectors]]
match = { repository = "acme/acme", kind = "deploy" }
label = "operation"
```

Within its stream, a stage of a label running fewer agents than it is
owed starts before every stage of a label running what it is owed or
more, whatever their priorities. An agent a label is owed and does not
use is lent while it has nothing waiting, and is its own again at the
next agent to end. An agent a label holds reserved and does not use
stays empty for its own next stage and is never lent: no stage of
another label, and no stage of no label, starts in it. A label holds
reserved no more than it is owed. flume ends no agent for what a label
is owed.

Take `work` above with no operation place waiting. Four construction
places run, and a research place of no label waits, since the one
agent left is held reserved for operation. An operation place launched
then starts at once in it. A second operation place waits until the
next agent ends, then starts before the research place and every
construction place waiting, whatever their priorities, and no agent
running is ended for it.

A place's label is read at each start, from the first of, in the order
that gives its stream:

| Source | Status names it |
|---|---|
| the host's selector for its repository and kind | `host-repository-kind` |
| the host's selector for its kind | `host-kind` |
| the host's selector for its repository | `host-repository` |
| the label its kind declares | `kind` |

An agent counts toward the label it started under until it ends, so a
label changed while it runs takes the place's next start. A label is
one word of letters, digits, `-` and `_`. flume's own kinds declare
none.

A stream holds what its labels are owed only where it states a bound,
and in one that states none status says what they are owed is passed
over. A stream starts no stage while its labels are owed more together
than its bound, or a label holds more reserved than it is owed. Each of its starts is refused, naming the
stream and why, until the configuration is mended and the stage
retried ([what refuses](/reference/configuration/#what-refuses)). A label has no pool, account or bound of its own: those
are its stream's, and any key but `owed` and `reserved` in a label's
table refuses the file.

## Pools of accounts

A pool, `[pools.<pool>]`, lists accounts in order. Each account is a
`name`, the `program` it runs, an `env` that is its agents'
environment, and an optional `max_agents`, the bound on agents running
under it. It names nothing for its reading, which its program reports
([an account's reading](#an-accounts-reading)). A stage's pool is its stream's `pool`,
else the host's `[host] pool`. With no pool named anywhere, flume
chooses no account, and agents run under the login environment alone.

An account is **usable** for a start while it is unspent, is not past
its pool's threshold ([a threshold](#a-threshold)) and is under its own
bound, and runs the stage's program, or, for a stage whose layers name
no program, a program that can run it ([a pool chooses the
program](#a-pool-chooses-the-program)). At each start flume chooses an
account under the host's room lock, so two starts never take one
account's last room:

| `strategy` | The account chosen |
|---|---|
| `fill-first` | the first usable account in the pool's order |
| `least-busy` | the usable account running the fewest of flume's agents, equals in the pool's order |
| `most-left` | the usable account with the most of its allowance left by a fresh reading, then each with no fresh reading. Equals go by the fewest of flume's agents running, then the pool's order |

A start that carries a lost or hibernated conversation takes the
account its earlier start ran under first, while that account is usable
([the conversation carried](#the-conversation-carried)). Every other
start takes the strategy's pick, whatever account an earlier agent of
the same work ran on ([flume keeps no
affinity](#flume-keeps-no-affinity)). With no usable account the stage
waits for room, and status names the pool and
the soonest time an account of it is back, neither spent nor past its
threshold. `least-busy` counts flume's own agents alone, and not the
sessions you run yourself under an account. A reading counts all the
account has used, your own sessions' use among it.

Sign each account's configuration home in once, by running
`CLAUDE_CONFIG_DIR=~/.claude-work-1 claude` yourself, since flume
answers no sign-in on an agent's behalf.

### A pool chooses the program

Where no layer above flume's default names a stage's program and its
agent has a pool, the account chosen names the program. flume reads the
stage for each program of the pool's accounts and takes only the
accounts whose program can run it. A program can run the stage when an
agent profile binds it, it maps the stage's mode, and it takes the
stage's model, effort, instructions and own settings, or the stage
gives none of them. The pool's strategy then chooses among those
accounts as it always does, and the start passes that program's
entries: its value for the mode, its entry of a table of models or
efforts, and its own settings. Status gives the program from `account`:

```text
  agent flume:r:look--a:review:1 (codex, from its account) on the account codex-1 of work (from the strategy): working
    program = codex (from account)
```

So a stage that gives `mode = { claude = "auto" }` and names no program
runs only on the pool's `claude` accounts, since the table names no
entry for any other program. A stage that names no program and gives no
setting a program could refuse runs on whichever account the strategy
chooses, of any program the pool holds. With no pool, the stage runs
flume's default, `claude`.

flume keeps no record of the program an earlier stage ran. A stage
whose layers name no program runs the program of the account the
strategy chooses among those that can run it, though the place's
earlier stage ran another.

A conversation goes to no other program. A start that carries a lost or
hibernated conversation takes the account its earlier start ran under
first, while that account is usable and can run the stage. A spent
agent's stage may move to an account of another program, and then
starts afresh, its status saying the conversation stayed because the
account chosen runs another program.

### An account's reading

flume asks no one how much of an account's allowance is left. An
account's **reading** is the usage windows its agent program last
reported for it in a session flume started: for each window, how much
of it is used and when it resets. Claude Code reports its windows to its
plugins as each response comes back, and in every session flume starts,
flume's plugin passes each report to `flume hook usage` ([Claude
Code](/guides/claude-code/#the-plugin-flume-hands-its-agents)). flume keeps it as the reading
of the account that session runs under, in its own store of the host
beside the account's spent time ([state](/reference/state/#what-flume-host-keeps-of-the-host)),
with when flume took it and from which agent's session. Where your host
reads its accounts itself, an account may name that reading too ([the
host's reading](#the-hosts-reading)); otherwise it names nothing for
it:

```toml
[pools.work]
strategy = "most-left"
accounts = [
  { name = "work-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-1" } },
  { name = "work-2", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-2" } },
]
```

- A window goes by the name its program gives it: Claude Code's
  `five_hour` and `seven_day`, and a gateway's `spend_limit`. Its use is
  the share of the window used, from 0 to 100, and a spend limit past
  100 reads as 100.
- A reading is **fresh** for fifteen minutes from when flume took it, by
  the host's clock. A window whose reset has passed reads as nothing
  used.
- A report taken no later than the reading flume holds changes
  nothing, so two sessions on one account never turn its reading back.
- flume fetches nothing, asks no agent program or its maker what an
  account has left, and reads no account's sign-in. The one file of
  your host's it reads for a reading is the one an account's `usage`
  names.

An account flume runs no agent on keeps its last reading as it ages: it
goes stale after fifteen minutes, and a window it gives past the
threshold holds the account until that window resets, however old the
reading is. flume starts no agent on it to read it again: a newer
reading, the host's or a session's, frees it sooner ([a
threshold](#a-threshold)). An account no session of flume's has
reported for has no reading, and status says `no session flume started
has reported its windows`. An account whose program's profile gives no
windows has none either, and status says `its program's profile gives
no windows`. Neither refuses a start or fails a settle. An account
signed in with a key rather than a subscription reports no windows, so
it has no reading.

What an account has **left** is the least any of its windows leaves:
40% of its 5-hour window used and 80% of its 7-day window leave it 20.
Take a `most-left` pool over work-1 with that reading, work-2 whose
reading gives 60% and 30%, and work-3, for which no session has
reported. A first
place starts on work-2, which has 40 left to work-1's 20, and a second
place starts there too while the reading stands.
Once work-2's reading is twenty minutes old with none newer, the next
place starts on work-1, the one account with a fresh reading. Once
work-1 is spent, the next starts on work-3, which runs fewer of flume's
agents than work-2. A pool with no fresh reading anywhere chooses as
`least-busy` does.

A reading moves only when a session flume started on the account
reports its windows, or the host's reading is newer, so every start
between two readings goes to the account with most left, up to its own
`max_agents`. A place's later stage goes where the strategy sends it too,
though its earlier stage ran on another account ([flume keeps no
affinity](#flume-keeps-no-affinity)), and the threshold stops new work
on an account once a reading shows it near its limit.

### The host's reading

A host that reads its accounts' usage itself, as a usage reader that
runs every few minutes does, can hand flume that reading. An account's
`usage` names the file, and flume reads it at each choice of an account
and whenever status is asked:

```toml
[pools.work]
strategy = "most-left"
accounts = [
  { name = "work-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "~/.claude-work-1" }, usage = "~/.local/state/usage/work-1.json" },
]
```

The file is one JSON object, which your host writes whole:

```json
{ "read_at": "2026-12-15T19:50:44Z", "windows": [
  { "name": "7-day", "used": 100, "resets_at": "2026-12-20T05:00:00Z" }
] }
```

- `read_at` is when the host read the account, and each `resets_at`
  when its window resets, RFC 3339's with their offset. `used` is the
  share of the window used, from 0 to 100. A window with no `resets_at`
  names no reset. flume ignores every key the form does not know.
- flume takes the host's reading as the account's reading where its
  `read_at` is later than the reading the account's sessions reported,
  and the session's reading otherwise. It writes nothing of the file,
  and keeps nothing of it in the account's record.
- The older of the two still holds the account past its threshold
  ([a threshold](#a-threshold)) until the newer gives a window that
  resets within an hour of the same reset, under the threshold. So a
  full week the host reads holds the account though a session's later
  report gives only its 5-hour window.
- A file that is missing or not in the form gives no host's reading.
  The account keeps its sessions' reading, and status says `the host's
  reading not read:` and why, naming no path.
- `~` and `$VAR` in `usage` read against your login environment, at
  each read.

### A threshold

A pool's `threshold` is a whole percentage of a window, 100 where the
pool states none, so an account is used to its limit unless its pool
says less:

```toml
[pools.work]
strategy = "fill-first"
threshold = 85
```

An account whose reading gives any of its windows used to the threshold
or past it is **past its threshold**. It takes no new start, under any
strategy or for a lost conversation, until that window resets,
however old the reading is. So under `fill-first` and `least-busy`
too, an account near its limit takes no new work wherever it gives a
reading. A window's use can fall before its `resets_at`, as when you
reset an account's weekly window by hand. A newer reading shows it:
the host's reading, where the account names a `usage`, or a session's
report. flume starts no agent on a held account to read it again, so
no place loses a start to an account at its limit. A window that names
no reset holds the account only while the reading is fresh.

Its agents running work on where they are: flume ends and moves none of
them for the threshold. One whose turn stops at the account's usage
limit moves as a spent account's agent does ([a spent
account](#a-spent-account)). A stage started again off an account past
its threshold moves to another account, and status says which window
held the account and until when.

A reading lengthens no spent account's pause, and shortens one only
where it reads the window of the pause's own reset under its limit ([a
spent account](#a-spent-account)). An account spent at 13:00 until
15:00 stays spent until 15:00, though a reading at 13:30 gives its
5-hour window, resetting at 17:00, 10% used, and flume records no
account spent from a reading. Each holds the account on its own, so it takes a start
again only once neither holds it. A threshold under 100 leaves the last
of each window unspent, for agents running there to finish in.

A stream can also state a `threshold` on its pool's accounts, a whole
percentage from 1 to 100 of any window, so its work leaves more of each
window to the pool's other streams. Only the managed `config.toml` sets
it, as it sets a pool's:

```toml
[streams.vpp]
pool = "weyland"
threshold = 60
```

An account whose reading holds it past the stream's threshold, as a
reading holds an account past its pool's, takes no new start of that
stream's agents, under any strategy or for a lost conversation, until
the window stops holding it. A start of
another stream on the same pool reads the account by that stream's own
threshold and the pool's. The pool's threshold still holds every
stream's starts, so a stream's threshold at or above its pool's changes
nothing, and a stream that states none starts as the pool allows.

Its agents running work on: flume ends and moves none of them for the
stream's threshold. A stage of the stream started again off an account
past it moves to another account, and status says which window held the
account and until when. A stage of the stream that no account of its pool can
take waits for room on the host, and status gives as the pool's soonest
time the earliest an account is spent no longer and past neither
threshold. It holds back no stage of another stream that the pool can
start.

Status gives the stream's threshold among its lines, after its display,
and under it each account of its pool past it, with the window and the
time it resets:

```text
  stream vpp, priority 20: 1 agents running of 2, room for 1
    its agents open in the session vpp, the stream's name
    multiplexer herdr (the host's), view terminal (the default), terminal app ghostty (the default), title "vpp" (the stream's name)
    threshold 60% on the pool weyland
      work-1 past it in five_hour until 61200
```

A stream that states a threshold and has no pool runs its agents under
no account, and status says so: `threshold 60%, its agents under no
account`.

### A pool that cannot run a stage

A stage waits for room only while its pool holds an account of its
program that is spent, past its threshold or at its bound. Only then can
a reset or an agent's end make room for it. A pool that holds no
account of the program the stage's layers resolve refuses the stage,
naming the stage, the pool and the program:

```text
the stage code's agent runs claude, and the pool personal holds no account of claude, so no room it gives could start it (145)
```

flume reads the pool at the launch, from the host's configuration as it
stands then, and refuses the launch with nothing made. It reads the pool
again at each later start. So where you take a pool's last account of a
program away after the launch, the stage of that program is refused
when it comes to start. A stage already waiting for room is refused at
the next settle, whatever room the host has. A stage so refused
starts no agent, and its place waits for your retry: put an account of
the program back in the pool, then run `flume retry <place>`.

A stage whose layers name no program waits for room only while its pool
holds an account of a program that can run it, spent, past its
threshold or at its bound, and its want counts only those accounts. A
pool that holds no account of a program that can run it refuses the
stage, naming the stage, the pool and each of its programs with why it
cannot:

```text
the stage `code` names no program, and no account of the pool `work` can run it: `codex` cannot, as the stage `code`'s mode `{ claude = "auto" }`, from the layer `kind`, names no entry for `codex`; so no room it gives could start it
```

flume reads it so at the launch, from the pool as the host's
configuration declares it then, and asks the stream's terminal of such a
stage only at its start, under the chosen account's environment. It
reads it again at each later start, and the refusal waits for your
retry as above.

## The environment

An agent's environment is your login environment with its account's
`env` over it, and with each variable of its place's drive that the
host's agents tables name ([the place's drive](#the-places-drive)).
Nothing else gives one: not the launch, not the host's agents tables
beyond those names, not the repository or the kind. Nor do a
program's own settings: flume refuses or leaves out their `env` ([keys
another setting owns](#keys-another-setting-owns)). A launch from a
session signed in to another account changes nothing, since the agent's
environment never comes from the launching session.

In an account's `env`, a leading `~` is your home and `$VAR` or
`${VAR}` is a variable of your login environment, read at each start. A
variable your login environment lacks refuses that start, naming it and
the account. Status names each variable and never shows its value.

The agent starts with:

- `HOME`, `USER`, `LOGNAME`, `SHELL`, `TMPDIR` and `LANG` as they stand
  for your user, and the `PATH` your login shell sets;
- its account's `env`, where it runs under an account;
- each of its `drive_variables`, set to the id of its place's drive;
- `BOOM_CORRELATION`, the id of its place's claims, where its repository
  binds the claims profile `boom` and the Boom there takes such an id; it
  stands over a value that the account's `env` gives;
- flume's own `FLUME_AGENT`, `FLUME_SECRET`, `FLUME_PLACE` and
  `FLUME_STAGE` ([the Claude Code plugin](/guides/claude-code/)).

A pane's shell reads no startup files. Text beyond ASCII in a prompt
reaches the agent whole only when that environment sets a UTF-8 locale,
such as `LANG=en_US.UTF-8`.

## A spent account

When an agent's turn fails at its account's usage limit, flume records
the account **spent** until the reset the limit's words name. It reads
Claude Code's own words, as the Claude Code release flume pins writes
them. A reset within a day is a time of day, as in `You've hit your
session limit · resets 5pm (America/New_York)`. A later one is a date
and a time, as in `You've hit your weekly limit · resets Nov 8 at 12am
(America/New_York)`, with the year after the day where it is not this
year's. Under some hosts' ICU the date and the time are joined by a
comma, as in `resets Dec 22, 7am (America/New_York)`, and flume reads
that too. A limit on a budget names its plan limit's reset, `your
weekly limit resets Nov 8 at 12am (America/New_York)`. Each is read in
the zone the words name. The record stands in flume's store of the host, so
every start on the host skips the account until then: no start
takes it sooner, an hour on or a day on.

A limit can reset before the time its words name, as when you reset a
weekly window by hand. A reading taken after flume recorded the account
spent ends the pause where each of its windows that resets within an
hour of the pause's end reads under 100%: the window of that limit has
room again. A host that reads its accounts every few minutes ([the
host's reading](#the-hosts-reading)) so frees an account reset by hand
within minutes. Where an agent that started after that reading stops at
the limit again, flume records the account spent again from then, and
no reading ends that pause before its reset. A reading that gives no
window of the pause's reset, or that was taken before flume recorded
it, leaves the pause as it stands.

Where the words name no reset, or one in a form flume does not read,
the account's reading names it: the host's reading, or the report of
its last session. flume holds the account until the latest reset of a
window that reading gives at 100%, and status gives that window and the
words beside the account's spent time. Only where neither the words
nor a reading names a reset is the account spent for an hour, and
status gives the words, so a person can see what flume could not read.
Once the hour has passed, starts take the account again, and an agent
that stops at the limit again spends it for another hour.

Once the spent agent is quiet, flume ends it and starts its stage again
on the account its pool chooses, or the stage waits for one, naming the
soonest time an account is back. Claude Code waits at its prompt once
its turn fails, and a terminal such as herdr may read no state for it
there. The agent's own record of the failed turn then reads it waiting,
so the move needs no one: the StopFailure hook asks flume host to settle
the place at once. A terminal that reads the agent working or asking
still holds it. No caller's word is needed, and the start counts as no
send-back. Other agents on the spent account work on until their own
turn fails. flume asks no one whether a limit has reset: the next
settle after the reset, or after the hour, finds the account usable.

### The conversation carried

The start after a spent agent goes on with that agent's own
conversation where the agent program can carry it to the account
chosen. Claude Code carries it when the chosen account's configuration
home reaches the transcript the spent agent wrote ([the Claude Code
plugin](/guides/claude-code/#a-conversation-carried)). flume then
starts the agent in that session, and its prompt is flume's words alone,
with the way to stop short:

```text
Your last turn stopped at your account's usage limit. This session now goes on under an account of the pool, with its conversation as it stood: carry on from where you stopped.
```

The carried start is a start like any other, with its own identity,
secret and record, and its record names the session it resumes. flume
takes its agent as the stage's only once the agent says it started in
that session ([the start check](#the-start-check)). A pool of one
account carries its agent's conversation across the account's own
reset, since its home holds the transcript.

Where the conversation cannot go to the account chosen, the start is
afresh. The fresh agent's prompt says, in flume's own words, that the
earlier agent stopped at its account's usage limit and that what it
committed and left is in the place. The agent reads only that.

A retry of a conversation reported lost carries it too. A conversation, a
`manual` stage with no deliverable ([kinds](/guides/kinds/)), is lost
when its agent stops with nothing delivered: its pane was closed, or
the host or the terminal restarted. `flume retry <place> --stage
<stage>` then goes on with the lost agent's own session. Its start takes the
account the lost start ran under first, while that account is usable,
of the stage's program and in the stream's pool, since that account
holds the conversation. Otherwise it takes the pool's strategy's pick,
as any start would, and carries where that account reaches the
conversation. A stream with no pool carries where the
login environment's configuration home reaches it.
Status names the account `(its conversation's)` where it came from the
conversation. The carried agent's prompt is flume's words, then the
retry's `--words`, then the way to stop short:

```text
Your session was lost and goes on here, with its conversation as it stood. Anything you had running then has stopped: read the place again before you carry on.
```

No carried start opens while a process runs its conversation, after a
spent agent or a lost one. A person may have resumed the session by
hand, in a pane of their own, or the terminal may have brought the lost
agent back in its pane. flume adopts, ends and sends nothing to that
process, and the stage waits as for room, never stalled, until a settle
reads that no process runs the session. Where flume cannot read whether
one does, the stage waits the same way, and status says what could not
be read. Claude Code's profile reads it from the program's own record of
its running sessions, in every configuration home the host declares for
it, and from the host's processes. On a program whose profile reads no
running session, a lost conversation's retry keeps waiting, since
flume never reads that no process runs it, and status says so.

Where the conversation cannot be carried, the stage starts afresh, and
status says why. Its transcript is gone, the lost agent never said it
started, so no configuration home is known to hold it, or no account
the start takes reaches it. The fresh agent's prompt puts flume's words
before the retry's:

```text
The stage's earlier agent was lost, and its conversation could not be carried, so this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.
```

Only the start after a spent agent and a lost conversation's retry
carry a conversation. Any other retry, a lost stage that is not a
conversation among them, a fix round, a later stage and the start after
an agent a caller ended start afresh. A construction stage's work is
what its place holds, and its lost agent stopped at no turn's end.

A carried start may not begin: its agent stops before it says it
started, says nothing by the stage's limit, never receives its prompt,
or comes up in another session. flume then sends it nothing more, ends
it once it is quiet, and starts the stage afresh at once, with no
caller's word and no send-back counted.

### Sharing one projects folder

flume copies, links and writes nothing in an account's configuration
home. Whether a conversation can go from one account to another is
yours to set up, once, with a link. Claude Code keeps each session's
transcript under its configuration home's `projects` folder, so
accounts that share one `projects` folder reach each other's
conversations. To let `work-2` carry on what `work-1` began, move any
`projects` folder of `work-2`'s aside, then link it to `work-1`'s:

```sh
mv ~/.claude-work-2/projects ~/.claude-work-2/projects.before
ln -s ~/.claude-work-1/projects ~/.claude-work-2/projects
```

Link each further account of the pool the same way. The link carries
both ways: an agent that began under `work-2` carries on under `work-1`
as well.

The link shares everything Claude Code keeps under `projects`: every
session's transcript under those accounts, your own sessions among them,
and what it keeps of each project there, its memory of each project
among it. Accounts you keep apart for a reason stay apart only while
their `projects` folders do. A pool whose homes share nothing works as
before: each spent agent's stage starts afresh, and status says why.

## flume keeps no affinity

An **intent** is the work a place serves: the name `flume launch
--intent <name>` gives, else the place's repository and base. It is a
fact of the place, which status gives, and it chooses nothing of where
or when the place's agents run. flume keeps no **affinity**, no record
of an earlier agent that picks a later agent's account or a later
place's stream. Each start takes the account of the conversation it
carries, else the pool's strategy's pick, and each place's stream comes
from its launch or the host's configuration ([a place's
stream](#a-places-stream)). So one piece of work's agents can run on
several accounts, and the pool's accounts drain evenly. Agents on one
account share each layer of their context that they have in common;
agents on two accounts share no prompt cache.

A move between accounts is a fact of a stage. A start of a stage that
goes to another account than the stage's last start ran under, because
that account is spent, past its threshold or at its bound, records the
stage's move, and status says that the agents after it start without
the earlier account's cache.

## The start check

At each start flume records what the agent is to run under: its
program, its account, and a digest of each variable of its account's
environment, of each of its drive variables, of `BOOM_CORRELATION` and
of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`.
Where a layer gives a mode, the record holds it as passed. The
start's secret keys each digest, so the record holds no value and
tests no guess. `PATH`, `SHELL` and the rest of the login environment
are not in it. Nor is a credential the agent program keeps from the
programs it starts, its hooks among them: Claude Code keeps
`CLAUDE_CODE_OAUTH_TOKEN` and its other tokens to itself, so an
account's token reaches the agent and is never compared.

The agent's SessionStart hook compares its own program and environment
with the record before it says the agent started, and, where the record
names a session the start resumes, the session it runs in. A pane
brought back without its environment, a program started again by hand,
another `claude` found earlier on `PATH`, or a carried start that came
up in another conversation then differs. The hook acks nothing,
records what differed by name, and starts a settle. flume takes that
agent as no stage's agent: it sends it no prompt, ends it once it is
quiet, and starts the stage afresh under its settings. A second
difference in a row, or an agent still not quiet at the stage's limit,
ends the stage **never begun**, naming the variables.

Claude Code names the mode a session runs in only with a prompt, so its
mode is compared at the start's first prompt. The plugin's
UserPromptSubmit hook compares the session's mode with the one its start
passed, Claude Code's `default` read as `manual`. Where the account's
configuration disables the mode asked, Claude Code begins in another,
and the hook then blocks the prompt, so the agent takes no turn, and
records both modes. flume treats that start as it treats a variable
that differed: it ends the agent once quiet and starts the stage
afresh. A second start in another mode ends the stage never begun,
naming the mode asked and the mode it began in. Once a start's first
prompt is taken, its session's mode is its own. A later prompt, and a
session resumed or compacted, compare none, so a mode you move in the
pane stops nothing. Where a program's profile cannot read its mode
back, the start records the mode passed and compares none, and status
says the mode was not read back.

Status lists each such start with each variable's name, whether the
program differed and the modes asked and begun, never a value.

## What status shows

```text
  stream work (from host-repository), label construction (from host-kind), intent of /home/you/src/acme on main
  agent flume:f5f5e14159a8:fix--the-parser-reads-tabs:code:1 (claude) on the account work-1 of work (from the strategy): working, on the model sonnet (from host-kind), in the mode edits (from host-kind) passed as acceptEdits, at the effort high (from host-kind) passed as high, not read back
    in the session work, the stream's name
    its terminal herdr, the host's
    effort = high (from host-kind)
    env.CLAUDE_CONFIG_DIR = <set> (from account)
    context.1 = goals, 1824 characters, sha256:0d4f3b1c7a5e2968b0c7f1d2e3a4958677685940312f2e1d0cbfae9d8c7b6a50 (from repository)
    context.2 = handbook {"of":"repository"}: handbook print, 113446 characters, sha256:6b0f5c1e9d274a83b5e6f0c2d7a19e48c3b2f6a05d8e7194ab60c5d3f2e81b97 (from repository)
    keep_open = 1h (from default)
    mode = edits (from host-kind)
    model = sonnet (from host-kind)
    program = claude (from default)
```

A place gives its stream and its label, each with where it came from,
and its intent. Its current agent gives the session and the
multiplexer it opened in, each with where it came from. An agent that
opened in a session its stream names for its kind or its stage says
which, as `in the session work-design (stream work, kind research)` or
`(stream work, stage release.review)`. Its
current agent gives its account, with `from` saying whether the pool's
strategy or the conversation it carries chose it, and each variable `env.<NAME>` from `account` as `<set>`, its
`model` with its layer, and for a table the entry it took and the name
passed, and its `mode` with the value passed and whether it was read
back. Each `context.<n>` gives an entry of [what it started
with](#what-an-agent-starts-with), by its place in the list: the entry,
the command where one gave the text, how many characters it has and its
SHA-256, or that it was left out and why. Its `effort` gives the word passed, and for a table the entry it
took, which nothing reads back, and the account's
variable that outranks it where its account's `env` names one ([give it
in the layers](#give-it-in-the-layers-not-the-account)), and its
`keep_open` gives its time with its layer. It gives its
program's own settings, each with its layer and its file ([what status
gives](#what-status-gives)). The place lists its `moves` and each start
in `unsettled`.

A change whose code a caller retried once its account, work-1, was
spent runs its code again on work-2 from the strategy, and gives the
stage's move:

```text
  agent flume:f5f5e14159a8:change--csv-export:code:2 (claude) on the account work-2 of work (from the strategy): working
    env.CLAUDE_CONFIG_DIR = <set> (from account)
    keep_open = 1h (from default)
    program = claude (from default)
  moved: code moved from work-1 to work-2 at 1793291334, work-1 spent, its agents after starting without work-1's cache
```

A stage its pool cannot run reads `refused` on its line, with the
refusal's words after `refused:` ([a pool that cannot run a
stage](#a-pool-that-cannot-run-a-stage)).

The agent of a start after a spent agent says whether it carries that
agent's conversation, and the stage's move says whether the
conversation went with it. Where it stayed behind, the agent's line
says why, naming the variable and never a path:

```text
  agent flume:f5f5e14159a8:fix--the-parser-reads-tabs:code:2 (claude) on the account work-2 of work (from the strategy): working
    env.CLAUDE_CONFIG_DIR = <set> (from account)
    keep_open = 1h (from default)
    program = claude (from default)
    starts afresh after start 1: the chosen account's configuration home (`CLAUDE_CONFIG_DIR`) does not reach its conversation: its `projects` folder is not the stopped account's
  moved: code moved from work-1 to work-2 at 1793291334, work-1 spent, its conversation stayed behind, its agents after starting without work-1's cache
```

Where it went, the agent's line reads `carries the conversation of
start 1` and the move `its conversation with it`. A carried start that
did not begin is listed with what happened, `carried and not begun:
code's start 2 at 1793291340: the start that carried its conversation
ended before it said it started, and its stage started afresh`.

The host gives its `streams` and its `pools`. Each stream gives its
running agents, bound, room, queue, session, multiplexer, view,
terminal app, title and labels, and each session it names for its
kinds and stages, with the kinds and the `<kind>.<stage>`s it names it
for and the layer each came from. Each pool gives its strategy and
threshold, and each account with its agents running, bound, spent time,
reading, and what holds it past its threshold ([a pool's
accounts](#a-pools-accounts-and-their-readings)). A stream gives each
label as `label <name>: owed <n>, reserved <m>`, with its agents
running and its stages waiting, and a stage waiting gives its label.
Under each label it names the starts that label runs, each as `<place>
<stage> on <pool>/<account>: <observation>`, or `on no account`, then
each label a start ran under that the stream gives no share, as `label
<name>, which the stream gives no share`, and the starts of no label
under `no label`. Every agent the stream's count
holds is named there once, so its number always comes with as many
starts. A stream that states no bound says `what its labels are owed is passed
over: it states no bound`. A stream whose labels or
multiplexer refuse its starts says `it starts no stage:` with why, and
one whose terminal app names no profile says `it opens no view:`, its
stages starting as before. A table for a kind or a stage that refuses
the starts that read it says `it starts no stage that reads <table>:`
with the refusal ([a stream's sessions](#a-streams-sessions)). Last
come the stream's stages that wait to start: each waiting for room as
`waiting for room:`, in the order they would start, then each stage of
its live places that waits on its caller's word as `waiting on its
caller:`, the earliest first. Each gives `waits:` and the one reason
that holds it, the first of these: its caller's retry, as its kind says;
its place's readiness, which failed and waits on its
caller's retry, with the step; its conversation, which a process still
runs; a source of its context, which flume could not ask, with why; a pause of the stream for its drive; room, under the stream's
bound, past its other labels' reserved share or under the host's
bound, with that bound; an account, none of its pool usable, with the
soonest time one is free; else its turn, with how many stages ahead of
it can start. Then comes the local layer, with each value it set and
each key passed over with its pin; one that was not taken stands at the
top of status instead:

```text
  stream work, priority 30: 5 agents running of 5, room for 0
    its agents open in the session work, the stream's name
    it names the session work-design for the kind research (from managed)
    it names the session work-review for the stage release.review (from local)
    multiplexer herdr (the host's), view terminal (the default), terminal app ghostty (the host's), title "Work Agents" (the stream's title)
    label construction: owed 2, reserved 0, 3 agents running, 0 waiting
      change--csv-export code on work/work-1: lives, working
      change--pdf-export code on work/work-1: lives, working
      fix--date-parse code on work/work-2: lives, working
    label operation: owed 2, reserved 1, 1 agents running, 1 waiting
      deploy--canary code on work/work-2: lives, waiting
    no label: 1 agents running
      research--caching talk on work/work-1: lives, working
    waiting for room: /home/you/.local/share/flume/places/f5f5e14159a8/deploy--rollout's code in work as operation, priority 0, waits: room, the stream work at its bound of 5
    waiting on its caller: /home/you/.local/share/flume/places/f5f5e14159a8/fix--date-format's code in work, priority 0, waits: its caller's retry, as its kind says
  the host's local layer is taken, setting:
    streams.work.kinds.release.stages.review.session = "work-review"
    streams.work.priority = 30
    streams.work.max_agents passed over: the managed layer pins streams.work.max_agents
```

### A pool's accounts and their readings

A pool gives its strategy and its threshold, then each account with its
configuration home and its reading under it. The home is the folder
its program keeps its settings in under that account, Claude Code's
`CLAUDE_CONFIG_DIR`, read against your login environment as a start
reads the account's `env`; an account whose `env` gives none shows
none, and one whose value names a variable your login environment
lacks says `no configuration home:` and why. A reading gives each
window's use and reset, then when flume took it and from which agent,
`stale` where it is no longer fresh, and how long ago. A window whose reset has passed
reads as nothing used, as a start reads it, so status gives it as
`reset at` that time, `no reading since`, and not its old use. An
account with no reading says `no reading:` and why. A reading from the
host's file says `from the host's reading`, and an account whose
`usage` file could not be read says `the host's reading not read:` and
why. An account past its threshold says which window holds it and
until when, and a spent account the time it is spent until: it takes
no start before then. Status gives no path but each account's
configuration home.

```text
  pool work, most-left, threshold 90%:
    work-1 (claude): 2 agents running of 4
      configuration home /home/op/.claude-work-1
      five_hour 93% (resets 1793304000) · seven_day 55% (resets 1793520000) · taken at 1793291300 from flume:b3e4c15d5ebe:fix--parser:code:1, 40s ago
      past its threshold in five_hour until 1793304000
    work-2 (claude): 1 agents running, no bound of its own
      configuration home /home/op/.claude-work-2
      five_hour 40% (resets 1793304000) · seven_day 35% (resets 1793520000) · stale, taken at 1793290280 from flume:b3e4c15d5ebe:fix--lexer:code:1, 17m ago
    work-3 (claude): 0 agents running, no bound of its own
      five_hour reset at 1793286000, no reading since · seven_day reset at 1793289600, no reading since · stale, taken at 1793280000 from flume:b3e4c15d5ebe:fix--docs:code:1, 3h 9m ago
    work-4 (claude): 0 agents running, no bound of its own, spent until 1793520000
      no reading: no session flume started has reported its windows
      the host's reading not read: the file is missing
    work-5 (claude): 1 agents running, no bound of its own, spent until 1793520000
      7-day 100% (resets 1793520000) · taken at 1793291100 from the host's reading, 4m ago
      past its threshold in 7-day until 1793520000
```

A move off an account past its threshold names the window and its
reset:

```text
  moved: code moved from work-1 to work-2 at 1793291334, work-1 past its threshold in five_hour until 1793304000, its agents after starting without work-1's cache
```

A stage waiting for an account of its pool names the soonest time an
account of the pool is back, neither spent nor past its threshold:
`waits: an account, none of the pool work usable, the soonest free at
1793304000`. Room comes before an account: a stage on a full host whose
pool has none usable waits on the host's room.

The [state reference](/reference/state/) lists the JSON fields.
