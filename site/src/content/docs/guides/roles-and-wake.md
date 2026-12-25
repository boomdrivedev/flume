---
title: Roles and wake
description: A recipient that is a role of a stream rather than a session, the roles a source of the host declares, the run flume launches for one or the agent that already holds it, the answerer behind a stream, and flume wake.
sidebar:
  order: 5
---

A recipient is most often a session: the pane that launched the place. A
session can end, and an end delivered to a session nobody runs is
delivered to nobody. A **role** is a recipient that outlives any one
session, such as a planner that reads every landing and plans the next
piece of work, or an operator that answers what no other role takes up.
A source of the host's kinds declares its roles, and flume launches a
run of a role whenever an end is pending for it and no run stands.
Where the source names an agent that already runs for the role, flume
delivers into that agent instead ([an address an agent already
holds](#an-address-an-agent-already-holds)).

## A role's address

A role's address is `<stream>/<role>`: the role `<role>` of the stream
`<stream>`, a [stream](/guides/agent-settings/#streams) the
host declares. `east/ops` is ops of the stream `east`. Each part is a
word of letters, digits, `.`, `_` and `-`. Any recipient name of that
form is an address; any other name is a session's.

The stream says where a role's run runs and how much of the host it
takes. It never bounds whom a place may ask: a launch may name any
stream's role as its recipient, and a stage's agent may put its
question to any stream's role ([who answers a
place](/guides/callers-and-holds/#who-answers-a-place)). A
launch, a wake and a recipient write an address whole:

```sh
flume launch --kind fix --name the-parser-reads-tabs \
  --brief "The parser drops a tab after a quote." --recipient east/planner
```

## Roles come from a source

A source of kinds the host declares
([kinds from a source on the host](/guides/kinds/#kinds-from-a-source-on-the-host))
may also declare the roles it answers. Its file in `sources/` names
`roles`, the file holding them, which the source's own tool writes:

```toml
# ~/.config/flume/sources/acme.toml
kinds_dir = "~/.local/share/flume/kinds/acme"
roles     = "~/.local/state/acme/flume/roles.toml"
```

The roles file holds one entry for each address the source answers,
on every stream it runs in:

```toml
# ~/.local/state/acme/flume/roles.toml, written whole by acme's tool
[roles."east/operator"]
kind = "operator"
repository = "~/src/acme-records"
name = "east"
intent = "east-operator"
answers = "Whatever reaches the stream's work from outside it, and a question no role took up."
answerer = true

[roles."east/ops"]
kind = "ops"
repository = "~/src/acme-records"
answers = "A live system: what is deployed, a credential, a deploy, a landing that failed."

[roles."east/ops".agents]
model = "opus"

[roles."west/ops"]
kind = "ops"
repository = "~/src/acme-records"
answers = "A live system of the stream west."

[roles."north/planner"]
carried = true
answers = "The work's scope, for the stream north, which runs on another host."
```

flume reads every source's roles as their files stand at each launch,
wake, start, stall and status, and writes nothing in them. The
[configuration reference](/reference/configuration/#a-sources-roles)
gives every key and fault.

The roles are the source's because every fact of a role's run is: its
kind, the repository it reads, its name, its settings and what it
answers. A source that runs one role on ten streams writes ten
addresses, each run by the same package. What stays the host's is its
own:

- **the source, declared** in `sources/`, saying where its packages and
  its roles lie, since the host decides whose kinds and roles run under
  its accounts;
- **the lock of the source's kinds**, the host's trust in the content
  that drives agents with its accounts
  ([the locks of kinds](/reference/configuration/#the-locks-of-kinds));
- **its streams**, with their room, pools, terminals and labels' reserves.

The host's configuration names no role and no answerer. A
`config.toml` that gives a `[roles]` table cannot be read, and every
command says so, naming the source's roles file as the place a role is
declared.

## The run that serves a role

A run's entry names the kind and the repository, and may give the run's
`priority`, `base`, `brief`, `name`, `intent` and `agents`, its agents'
settings as a launch's `--agent` gives them. Its kind is one of its
source's own, `kind = "ops"` or `kind = "acme/ops"`, launched as
`acme/ops` at the version the locks pick. A wake whose kind no lock
records is refused, as a launch's is.

A run of the role is a place like any other, launched as a caller's
launch would be:

- **its name** is the entry's `name`, else `<stream>-<role>`, so
  `east/ops` runs as the place `ops--east-ops`, and two streams' runs of
  one role are two places;
- **its stream** is its address's, and its label its kind's, so its
  room, its pool and its terminal are that stream's;
- **its intent and settings** are its entry's, standing as a launch's
  in their layers ([agent settings](/guides/agent-settings/));
- **its role** is the address, which its agents carry as their session's
  name. It has no recipient of its own.

Since one address makes one place, at most one run of an address stands
at a time. A run an earlier flume named by its role alone is found by
its role.

A role's run lands nothing. Once its last stage delivers, the settle
that reads it declares the run done, with no caller's word, and tidies
it. The next end pending for the address wakes another run, which
collects what came since.

## A standing role

A role whose kind has one stage, a conversation its kind hibernates,
is a **standing role**: one conversation that stays with the role
across many deliveries, sleeping between them. Its entry names the
repositories it reads in `repositories`, in place of `repository`, and
may name in `kinds` the kinds it launches its projects as, each with
the words of when it serves:

```toml
[roles."east/ops"]
kind = "desk"
repositories = ["~/src/acme-records", "~/src/acme-site"]
answers = "A live system: what is deployed, a credential, a deploy, a landing that failed."

[roles."east/ops".kinds]
fix = "A failing landing or check."
change = "A change a design asks for."
```

Its place is one folder under flume's own data directory, at the
location a place of its first repository named `desk--east-ops` would
have. The folder holds a checkout of each repository, named for the
repository's folder less a trailing `.git`, detached at its default
branch's tip on no branch. The place has no branch, runs no readiness
step, commits nothing and lands nothing. flume makes it whole or not at
all: where one checkout cannot be made, flume removes the ones it
made, and the wake is refused naming the repository and why.

Each start of its stage moves each checkout to its base's tip, read
where the repository's merge queue says the base lives, before its
agent opens. This holds for a resume and a retry as for the first
start. git's own checkout moves it, never forced: a change in the
checkout that the move would overwrite keeps the checkout where it
stood, and status names the move not made, with the tip and git's
words, until a later start moves it. flume discards no change.

Its prompt gives, after the roles a stop-short may name, the kinds its
entry names, each with its words, and says to launch work that must be
committed or runs past one turn as a place of one of them, by `flume
launch` in the repository the work is in, naming no recipient. Such a
place reports to the role's address, so its ends come back to the role.
flume refuses no launch for its kind missing from `kinds`: the list is
the role's guide, not a bound.

A wake refuses a standing role's entry, naming the address and why,
where its kind lands, where its stage's prompt asks for `{{branch}}`,
`{{base}}`, `{{change}}` or `{{report}}`, which nothing fills for a
place with no branch, where an entry gives `repositories` for a kind
whose stage is no hibernating conversation, or where it gives
`repository` for a kind whose stage is one.

### A delivery resumes it

While the role's conversation hibernates, an end or a message at its
address that it has not read resumes it: one fresh agent carries its
own session, and its prompt is everything it has not read, as one
batch, each with how long ago it was recorded, then the way to stop
short. This holds for any role whose run's stage hibernates. A settle
that reads the delivery resumes it, and so does `flume wake` and a
message to the address. Each delivery counts handed once the resumed
agent reads its prompt. A run that hibernated waiting on its answer
takes no delivery until the answer resumes it. A role's conversation
with a delivery it has not read, or a message it has not confirmed,
never hibernates on its idling: its quiet starts again once it has.

The role ends only at its caller's word, `flume finish`, `stop`, `drop`
or `done`. Its finish declares it done and tidies its place, checkout by
checkout, keeping the whole place while any checkout holds a change
or a file neither committed nor ignored. The next end for the address
wakes a new place, its checkouts at each base's tip then.

## When a role wakes

A role wakes in two ways:

- **An end or a message at its address that nothing has read.** A
  settle that finds one with no run live or waiting launches the run,
  inside that settle, whether or not a notice told an earlier run of
  it. One a run read, by a wait, its inbox or its prompt, and did not
  confirm wakes no run again, so a run that never confirms what it
  reads wakes no run after it; the prompt of the next run that something
  else wakes carries it.
- **`flume wake <address>`**, for another tool that carries word of
  something flume cannot see, such as a person's answer or a message,
  and wants the role to look.

A wake of an address whose run is live or waiting makes nothing, and
the answer says the run is live or waits. A wake of an address whose
run hibernates resumes that run where a delivery waits at the address,
and launches nothing ([a delivery resumes it](#a-delivery-resumes-it)). An address an agent already
holds wakes no run either way. Nothing wakes an address that no source
declares, two declare, or whose entry is at fault: its wake is refused
saying why, and status lists it under the host's `addresses`, with its
pending ends and why it wakes nothing:

```console
$ flume wake east/reviewer
refused: east/reviewer wakes nothing: no source of the host declares east/reviewer
```

flume decides nothing of what the run does. Its kind's prompt says
that.

## How a role reads its ends

[A notice](/guides/callers-and-holds/#ends) tells the address's live
run that ends or messages wait, by the program's own channel, or typed
into its pane, found again by its agent's herdr name when the pane
moved. When no run is live the end stays pending, and the wake launches
one, whose prompt carries it. A hand-over delivers nothing: the end
stays pending for the address until the run confirms it by its key.

Inside the run, `flume wait` and `flume inbox` act for the role by
default: an agent flume started carries `FLUME_PLACE`, and a command
run there takes the role that place serves as its recipient. So the
run's first act can be:

```sh
flume inbox --json
```

which collects every end pending for its address, on every place of
the host, each handed to the address, with its delivery's key. Once
the run has acted on one, it confirms it as the address,
`flume confirm --recipient <address> <key> --json`, as the inbox prints
it, or it collects with `--confirm` where
taking an end is acting on it. An end the run leaves unconfirmed stays
pending for the address, shown expired in status once the host's span
passes. Its `waiting` gives every place that waits on the address,
delivered or not, with the question, its key and any hold on it
([flume inbox](/guides/callers-and-holds/#flume-inbox)).
A run woken after another sees every question still waiting on its
role, whichever stream asked it.

## The answerer behind a stream

A run's or a standing agent's entry may give `answerer = true`: that
role **stands behind** its address's stream, as `east/operator` stands
behind `east`. The answerer is the stream's last word on its places:

- a launch into the stream that names no recipient, sets no
  `$FLUME_RECIPIENT` and runs in no terminal session takes the answerer
  as its recipient;
- every stall of a place in the stream reaches the answerer, besides
  the place's recipients and the role its question named
  ([stalls](/guides/callers-and-holds/#stalls));
- a role's run that stalls has its stall delivered to the answerer, and
  never to its own address.

One role stands behind a stream at most. Where two do, of one source or
two, the stream has none: status names both, and a launch that would
take it is refused naming both. A stream no role stands behind has no
answerer, and its places name their recipients or run in a session.
flume reads the answerer from the sources at each launch and each
stall, and keeps nothing of it.

Status gives each stream's answerer with its source, and each place's
recipients with where they came from:

```text
  recipients: east/operator, from the stream's answerer, declared by acme
```

The answerer's own run has no one behind it. Where it stalls, its stall
reaches no one, and status names it under the host's addresses:

```text
  0 ends pending for east/operator, its run ~/.local/share/flume/places/f5f5e14159a8/operator--east
    its run ~/.local/share/flume/places/f5f5e14159a8/operator--east stalled: a retry of turn, which reached no one
```

## An address on another host

A source may answer a stream that runs on another host. Its entry there
gives `carried = true`, and `answers` where the role answers questions,
and nothing else. flume launches nothing for a carried address. It
takes a launch naming it, lists it by its whole address for a stage's
question, and keeps its ends pending for the tool that carries them to
the role's host. A `flume wake` of it is refused, saying its source
declares it carried, its run on another host. Status says so:

```text
  1 ends pending for north/planner, no run; acme declares it carried, its run on another host
```

## An answering run's way with a question

A role whose entry gives `answers` is offered every question a stage's
agent addresses to it, and every stall of a place it stands behind. flume
reaches the role, gives it the question with its key, takes the hold
that says the role is on it, and takes the answer once. What the role
does is its kind's. A kind that answers can follow this way:

1. **Collect.** Run `flume inbox --json` for its address and read
   `ends` and `waiting`. Confirm each end once acted on, by
   `flume confirm` with its `delivery` key.
2. **Hold what it takes**, before anything else, so a long turn does
   not stall the place:
   `flume hold <place> "east-ops has it" --waiting --for 1h`.
3. **Answer what is its own**, naming the key, so the answer is taken
   once: `flume retry <place> --stage <stage> --answers <key> --words
   "<answer>"`. While the asking agent is kept open, the answer reaches
   its session; otherwise a fresh agent carries it.
4. **Pass what is another role's**, of its own stream or another's,
   by its source's own means, and hold the move naming the address:
   `flume hold <place> "passed to west/ops" --waiting --for 1h`.
5. **Say what is a person's.** Hold first, then hand the question to
   its source's own code, which puts it to the person once, keyed by the
   place and the end's key, so a second asker finds it already put.
   Hold again naming where it waits, with a bound of a day or more. Once
   the person answers, that code carries their words back as the
   place's retry naming the key. No agent rewords the question or
   carries the answer.

The answerer, on a stall, reads the stall's words and any hold that
lapsed. Where nobody had the question, it passes it once to the role
whose it is. Where the person has it, it holds again and puts nothing
to them a second time.

A retry refused for its key means another answered first: the refusal
names who and when. A stage's agent never asks a person itself; it
asks by `flume needs` alone, and whoever answers decides whether the
question is a person's.

## An address an agent already holds

A role may already have an agent of its own: one a person or another
tool started and keeps running in a herdr session, under a name herdr
knows it by. Its source's roles file gives the address that agent in
place of a run:

```toml
[roles."east/planner"]
agent = "east-planner"
session = "acme"
answers = "The work's scope: work outside the goal, the order of work."
```

| Key | Meaning | Left out |
|---|---|---|
| `agent` | the name the multiplexer knows the agent by, as `herdr agent start <name>` gives it | the entry is a run's |
| `session` | the session the agent lives in | the session of the address's stream |
| `answers` | what the role answers, which lists it for a stage's question | not listed |
| `answerer` | `true` where the role stands behind its address's stream | `false` |

The agent is found in its address's stream's multiplexer, the stream's
own, else the host's. With no `session`, flume looks in the session the
stream's own agents open in: the stream's `session`, else the stream's
name, and the multiplexer's own session for a default stream that names
none.

An entry gives an agent or a run, never both. An entry giving `agent`
beside `kind`, or beside a run's other keys, declares nothing for its
address, and status names it. flume checks no rule of herdr's on the
name: a name herdr cannot hold is one it never lists, and status says
it found none.

### What goes in, and when

Each settle that reads an end pending for the address asks the stream's
multiplexer for the agents in the session and looks among them for the
entry's name. Where it finds exactly one, waiting, a notice of one line
goes into its pane, as into any recipient's, for everything pending at
the address, and each stays pending until the agent confirms it. A
notice it does not act on is posted again on the same times as any
other ([ends](/guides/callers-and-holds/#ends)). flume keeps nothing of
where the agent was. It finds the agent again at each delivery, so an
agent started again under the same name in the session takes the next
notice.

No notice goes in while:

- the session holds no agent of the name, or more than one;
- the agent is at work or asking a question, or herdr cannot say what it
  is doing;
- the session does not run, the stream's multiplexer is one flume
  carries no profile for, or the multiplexer cannot be read. The
  printed command holds no agent a name finds.

The first settle that finds the agent waiting posts one notice for all
that waits, so an agent back after a day away reads one line for that
day. Meanwhile `flume inbox --recipient east/planner` collects what is
pending, and what it handed over is told by no notice after. herdr
forgets the name of an agent that starts again inside its pane, as
after a `/clear`, and the address's ends wait until its keeper names it
again. A question left pending reaches the answerer behind the asking
place's stream at its stall.

flume trusts the name. It did not start the agent and checks no
identity for it, so an agent that takes the name in that session takes
the address's ends.

### The agent's own commands

A command the agent runs in its own pane that names no recipient acts
as its address. `flume confirm <key>`, `flume inbox` and `flume wait`
confirm, collect and wait as `east/planner`, so the agent reads what
its notice points at and confirms it by its key with no flag, and a
retry or a message that answers a question records `east/planner` as
its giver. `flume launch` naming no `--recipient` takes `east/planner`
as the place's recipient, and status says where it came from:

```console
  recipients: east/planner, from the standing agent east-planner that launched it, declared by acme
```

flume finds the agent a command runs in as a delivery finds it: it asks
the stream's multiplexer for the session's agents, and the command acts
as the address where the one agent of the entry's name is in the pane
the multiplexer names for the command. Anything the command names comes
first: `--recipient`, then `$FLUME_RECIPIENT`, then a role's run's own
address. A command in any other pane acts as that pane's session, as
before, and so does one in the pane of one of two agents of the entry's
name, since no delivery reaches either, and one whose session flume
cannot read. flume asks the multiplexer only where a source gives an
address an agent and the command runs in a session the multiplexer
names, so a command from a plain shell asks nothing.

An agent its sources give two addresses names which with each command.
One that names no recipient is refused, naming the agent and each
address, and does nothing as either:

```console
$ flume inbox
refused: the agent east-planner this command runs in stands for east/ops and east/planner: name which with --recipient
```

`flume inbox --recipient east/ops` then collects what is pending for
`east/ops` alone. A launch so refused makes nothing.

### No run, and the wake

flume opens nothing for an address an agent holds and keeps no watch on
it. A settle launches no run for it, and `flume wake` launches nothing:
it answers that the agent holds the address, with where the agent
lives, what the multiplexer found and the ends pending for it:

```console
$ flume wake east/planner
east/planner is held by the standing agent east-planner in the session acme (the entry's), found waiting, so nothing was launched; 1 end pending
  ~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs: submission landed d185a879b51dba33555c036392b50443f4dfc5e8
```

Status lists every address an agent holds under the host's addresses,
pending or not, read when asked:

```console
  east/planner: the standing agent east-planner in the session acme (the entry's), found waiting; nothing pending
  east/design: the standing agent east-design in the session east (the stream east's name), none of that name there; 1 end pending
```

What it found is `found` with the agent's state, `none of that name
there`, `2 of that name there, so none takes a notice`, or `not read:`
with the reason. The session's source is `the entry's`, `the stream
<stream>'s`, `the stream <stream>'s name`, or the terminal's own
session.

### From an agent to a run

Which agent holds an address is its source's roles file's, read at each
delivery and each wake. The source moves the role onto a kind by
trading `agent` and `session` for a run's keys in that file:

```toml
[roles."east/planner"]
kind = "planner"
repository = "~/src/acme-records"
answers = "The work's scope: work outside the goal, the order of work."
```

The next end pending for the address wakes a run, and the agent takes
none. An entry that trades back sends the next end to the agent, even
while a run an earlier entry launched stands. Every launch names the
address as before, and nothing of the host's changes.
