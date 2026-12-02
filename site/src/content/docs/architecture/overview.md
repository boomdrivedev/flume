---
title: How flume is built
description: A core that knows git, the seven seams it reaches everything else through, and the profiles that bind each one.
sidebar:
  order: 1
---

A core that knows git, and seven seams it reaches everything else
through. They say how a place is made, where kinds are declared, how a
change is read, how an agent is started and read, where it runs, how
work lands, and where state is kept. Each seam is bound by a profile, so one core
works with herdr or a printed command, with sluice or no merge queue,
with OpenSpec or no change tool.

## The statement

The design is a statement of invariants in
[boomdrivedev/blueprints](https://github.com/boomdrivedev/blueprints),
`design/flume/requirements.md`: what is always true of flume and what
it never does, as numbered clauses, written so that any program
satisfying them is flume. The
[design book](https://boomdrivedev.github.io/blueprints/flume/) explains
it chapter by chapter. The rules a change to flume must respect, and
each decision the statement left open, are kept as claims in Boom. A
clause that no longer holds is changed first, never worked around in
code.

## The core

The core makes places, starts stages, reads their ends, submits,
delivers ends and tidies, using git alone. A place's state is its
events in flume's store, read back by one fold. Every act reads that
state, decides, and commits the events of what it decided, each
holding its own facts. A side effect, such as an agent's start or a
submission, begins with an event that names it and ends with its
outcome's, so a restart finds each one begun with no outcome and runs
it again. Every act is safe to repeat.

`flume host` is the one process of flume's that runs between commands.
Each command asks it and prints its answer. It decides the events of
each place one at a time, in the place's own task, so two commands
acting on one place at once leave it as one after the other would have.
Every side effect of a place runs beside the place's task, so the task
is free while it runs: a make, a readiness, a start, its prompt's send,
the answer to its program's trust question, an agent's close, a submit,
words handed to an agent, a batch of ends typed into a session, a tidy
and the place's removal among them. Each begins with its event, and its
outcome is one event. The place's task takes the next step from the
state that event leaves.

A **settle** reads every fact of a place again and takes each step that
is then allowed. flume host runs one in the place's task when the
place's events change, when its watch's round reaches the place, or
when a caller asks; never a terminal or a plugin of one.

## The seams

| Seam | What the core asks of it | Profiles |
|---|---|---|
| **the place** | make a worktree on a branch from a revision; make it ready; read it; remove it, and its branch only when the base holds its commits | `git-worktree`: plain `git worktree`, made ready and torn down by the steps the merge queue's profile gives it |
| **the kinds** | the kinds a repository declares at a revision, a launch's file declares, and flume's own; the repository's binding of its tools | the kind format, read from `.config/flume.toml`, a launch's `--kinds` file and the binary |
| **the change** | a change's facts at a revision: written, its tasks ticked, archived | `openspec`: OpenSpec's files, read with git |
| **the agent** | the command that starts an agent; whether it started, received a prompt, is asking, has work of its own running, ended; its last words; the way it stops short | `claude`: Claude Code with flume's plugin, read through its hooks' records and its transcript |
| **the terminal** | open an agent in a place; send it text; read its state and screen; close it; deliver a notice to a session; tidy what it made; show a place's clues, its stage and state as the agent's title, the short form of its line as the agent's row, and its base's count | `herdr`, and `printed`, a command printed for a person to run |
| **the merge queue** | where the base lives; submit a place; collect its outcomes; read the submission of a branch; one round of the base's queue | `sluice` |
| **the store** | the place's own folder: its materials, each kept by its digest, and its agents' records | the host's state directory |
| **the drive store** | flume's store: each place's events, committed in turn, the tables they give, and the id of each place whose tables changed | `livestore` |

The repository's `[profiles]` table binds the place, the change and the
merge queue; the host's configuration binds the terminal; the agent is
bound by the program an agent's settings name. A seam left unbound is
the no-tool profile, or unbound, and never guessed from another tool's
files.

The core names no tool: `herdr`, `sluice`, `claude`, `openspec` and
the rest appear only in profiles, and a profile implements its seam's
interface and nothing of the core. One profile never calls another.
The binary that binds them both hands the place profile what the merge
queue's profile gives a place: its readiness, built for the revision
the place's launch read, with the merge queue profile's reading of what
it printed as the readiness's steps; its teardown; and where the base
lives. sluice's profile gives `sluice equip <base> --at <revision> --json`
as the readiness and `sluice release` as the teardown, and reads no
`[tests]` key itself.

## The crates

| Crate | What it holds |
|---|---|
| `flume-events` | flume's store's schema, one folder for each version in weir's form, the Rust that weir writes from it, and the places its events make |
| `flume-seams` | the seams' interfaces and the types they share: held state, kinds, settings, ends |
| `flume-core` | the core: launch, start, settle, submit, deliver, tidy, and every caller's act |
| `flume-fakes` | a fake of every seam, for the core's tests |
| `flume-conformance` | the conformance suite: each clause of the statement as scenarios run against the fakes, and the clauses each covers |
| `flume` | the binary: the commands, the profiles, and the host's configuration and state |

Beside them, `plugins/claude` is the Claude Code plugin, which the
binary carries and writes for each agent, and `plugins/herdr` the herdr
plugin in shell: a startup that writes what herdr's configuration lacks
and exits, and a popup that reads status when a person opens it and
after each key that acts. It keeps no process and runs no settle; the
rows herdr's sidebar shows are clues flume's settles show. A caller
keeps watch over the host with `flume settle --every`, and flume runs
attended where none does.

## Surfaces

Every surface answers from the one core through one form: the command
line's `--json`, the MCP server's `status`, and what the herdr plugin's
popup reads from `flume status --json`. The form only ever gains fields, and
no surface computes a stage's end, a status, a submission or a tidy of
its own.

## What flume never does

- **It decides nothing about what to work on.** A caller names the
  repository, the kind, the brief, the name and the base.
- **It lands nothing.** It submits to the merge queue and reads the
  outcome; the merge queue decides. No code path commits, merges,
  rebases or pushes in a place, and the only branch flume moves is a
  place's own, at its launch and at its tidy.
- **It ends no stage on a quiet pane.** A stage ends on its
  deliverable, read at one head, or on its agent's word that it stops
  short.
- **It answers no question that widens what an agent may do.** It
  answers only whether the agent may work in the place's folder.
- **It removes nothing it did not make,** never a place holding work,
  and never a branch holding commits its base lacks.
- **No command waits on the merge queue.** A settle reads its
  outcome.
