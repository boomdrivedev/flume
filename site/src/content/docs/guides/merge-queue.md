---
title: Landing through sluice
description: How a place's work lands through sluice, from the submission flume makes to the landing it reads and the fix round a failure starts.
sidebar:
  order: 7
---

flume lands nothing itself. Once a landing kind's last stage delivers,
flume submits the place to the merge queue, reads the outcome at the
settles that follow, and tidies the place once the work lands. The
merge queue flume works with is [sluice](https://boomdrivedev.github.io/sluice/),
which tests each submission merged with everything queued ahead of it
and lands it only when that passes.

## Binding sluice

A repository names its merge queue in `.config/flume.toml`:

```toml
[profiles]
merge_queue = "sluice"
```

A launch of a kind that lands is refused in a repository that binds no
merge queue. flume never assumes one because sluice is installed or the
repository holds a `.config/sluice.toml`.

Once bound, flume reads where the base lives from the repository's
sluice policy, `.config/sluice.toml`, at the base's current revision,
and has sluice make each place ready and release it:

| In `.config/sluice.toml` | What happens in a place |
|---|---|
| `[branches."<base>"] remote` | flume reads the base on that remote through the host's fetcher ([`[host] fetcher`](/reference/configuration/#host)), sluice host's refresh or flume's own fetch at a launch, cuts each place's branch from that remote's copy of the base, and judges a branch's commits against it at the tidy; sluice fetches nothing for it |
| `[tests] toolchain`, `[tests] runner` | flume runs `sluice equip <base> --at <revision> --json` in each new place whose kind has a stage of an agent, at the revision its launch read, and sluice equips it as it equips its own runs' working copies: the toolchain, then the runner's install of what the place pins, its version check and its setup ([making a place ready](/guides/places-and-herdr/#making-a-place-ready)) |
| always | flume runs `sluice release` in the place before removing it, or, where the repository never made the place ready, as for a kind with no stage of an agent, `sluice release --accept-failure`, which frees what sluice holds and runs no release command of the policy |

flume reads no `[tests]` key itself. Which steps a place's readiness
runs, and what they install, is sluice's to read from the policy and
the place. The sluice that runs them is the one the host user's login
`PATH` finds, 0.67.0 or later, the first release with `sluice equip`.

## The submission

flume host is each place's one submitter. Once a place's worktree is
made, before its first stage starts, flume host asks sluice host, on
sluice host's socket, to claim that worktree and its branch for flume
host's own socket. sluice takes the claim only from the process that
serves that socket. A claim sluice host refuses, or one no sluice host
answers, leaves the launch whole: the first stage starts, flume host
says the refusal in one line on its error stream, and asks again after
each settle. flume host also claims each live place when it starts.

Once the last stage has delivered and its agent has ended, a settle has
flume host submit the place. flume host sends sluice host one `submit`
ask on sluice host's socket, as this command in the place would ask it:

```sh
sluice submit <base> --drive <drive> --priority <n> --no-wait --json
```

The ask also names the [line the place lands under](#the-line-a-place-lands-under).

`<n>` is the place's [priority](/reference/commands/#flume-priority) as
the submit is made, zero and negative numbers too; flume chooses none. A
submit again at the head of the place's live entry names that entry's own
priority instead, so the entry keeps its turn. A take of a base place's
base names its priority the same way.

flume runs no `sluice` command to submit. `<drive>` is the place's
drive, the one status gives it, `local` among them, so sluice keeps the
submission in its store of that drive. The ask carries no caller's
environment, no herdr, tmux or zellij session among it, so sluice
records the place's worktree as the submitter and pushes no outcome into
a pane. A `flume retry` or a settle in any other process asks flume host
to make the submission, and flume host makes it.

sluice refuses a submit from a claimed worktree that flume host did not
send, whatever runs it, a script among them: it submits nothing and
names the worktree, its branch and flume host's socket. flume never
passes `--check`, never waits on the verdict, and never submits through
any other tool. What sluice does with the submission, testing it on the
host or opening a pull request where the base takes them, is sluice's
policy. flume host releases the claim before it removes the place.

A place's agents never submit. flume's Claude Code plugin refuses
`sluice submit`, `git push`, and worktrunk's `wt submit` and `wt merge`
in a place's own session, and tells the agent to commit and leave the
rest to flume. It refuses nothing in a standing role's session, whose
place has no branch, which submits and pushes as its person does. The
plugin is the early word: sluice refuses a submit from a place's
worktree that flume host did not send, a script's among them, and
queues nothing.

A submit can take long, since sluice host may wait on a pass in flight
before it answers. The command that asked it waits for as long as it
takes: flume host sends it a line every ten seconds while it still makes
the submission, and the command gives up only where no line comes for 60
seconds. flume host makes the submission to its end even where the
command has gone.

## The line a place lands under

A release's notes are made from the first line of each landing. flume
submits a place under a line of its own, `<type>: <title>`, which
sluice writes as the first line of the landing's commit:

- **The title** is the one the launch gave with
  [`--title`](/reference/commands/#flume-launch), else the place's name
  with a space for each dash.
- **The type** is the one the place's kind [lands
  as](/guides/kinds/#a-kinds-fields), else `chore`. A fix lands as
  `chore` where its base is not the repository's default branch, since no
  release holds what it mends. Every other type stays on any base.

A title that starts with a type of its own, in lowercase letters, is the
whole line, whatever the kind and the base.

A [base place](#branches-that-land-on-branches), such as a bolt, lands
under its launch's title too, as `chore(bolt): <title>`, whatever type
its kind lands as and whatever its base is. The work on its branch landed
under lines of its own, so the notes name each piece once. A title with a
type of its own is the whole line here too, so one titled
`feat: People sign in with a passkey` adds a feature to the notes. A base
place launched with no title gives sluice no line, and lands under
sluice's own, which names its branch.

| Place | Lands on | Line |
|---|---|---|
| a kind with `lands_as = "feat"`, titled `Export the ledger as CSV` | `main` | `feat: Export the ledger as CSV` |
| the same kind, named `csv-export`, with no title | `main` | `feat: csv export` |
| a kind with `lands_as = "fix"`, titled `The export keeps its header` | `main` | `fix: The export keeps its header` |
| that fix, of a bolt | `bolt/spring` | `chore: The export keeps its header` |
| a kind that gives no type, titled `docs: Say how to export` | `main` | `docs: Say how to export` |
| the bolt itself, titled `People sign in with a passkey` | `main` | `chore(bolt): People sign in with a passkey` |
| the bolt itself, with no title | `main` | sluice's own: `chore(land): #12 bolt/spring` |

flume gives sluice no line for a take of a base place's base, and takes
none from a commit, a brief or an agent's words. Where flume
can't read the default branch, a fix keeps its type and is submitted all
the same. A sluice older than 23 December 2026 writes the line after
its own, as `chore(land): #12 feat: Export the ledger as CSV`.

## Reading the outcome

Each settle after the submission:

1. asks sluice host on its socket for the place's inbox, as `sluice
   inbox --json` in the place asks it, which gives each outcome sluice
   owes the place's worktree, and acts on each;
2. once the place's state holds what an outcome decided, confirms it on
   sluice host's socket, as `sluice confirm <key>` asks it, so no later
   inbox gives it again.

flume host runs neither command: it asks sluice host on its socket, and
starts no `sluice` process. A confirm is a change for sluice host, which
waits for the repository's pass in flight before it makes it, and flume
waits for it while sluice host says it is still at work. An outcome a
settle could not act on, or could not confirm, stays unconfirmed, and
the next settle is given it again. Where no sluice host answers, the
settle reads the inbox as unread, which `flume status` names, and the
next settle asks again. Where the inbox was read and gives nothing of a
submission that sluice's records hold failed or in conflict, the settle
acts on the record, and only confirms the outcome if a later inbox gives
it.

sluice's queue moves on its own once submitted, whichever way runs it:
sluice's own host process, which the host's service manager starts, a
daemon on this machine or another, or a forge's jobs. flume runs no round
of it, and starts no sluice host. Each settle only reads the outcome. So
flume needs sluice
0.114.0 or later, the first release that takes a submission's drive,
whose own process moves its queues as every release from 0.97.0 does.
flume reads sluice's version from sluice host's answer to its hello, on
the connection it submits on, and compares it by SemVer precedence, so a
prerelease past 0.114.0 takes the work and one of 0.114.0 does not. From
an older sluice, or one that names no version, as a build of sluice's
main does, it submits nothing: the place waits for you, with words naming
what sluice host said and the version flume needs. Once sluice is updated, `flume retry <place>
--submission` submits it. A sluice host before 0.121.0 takes no claim,
which flume host says, and takes the submission all the same.

sluice can decide a submission as it takes it in, as it can on a base
that takes pull requests when the work conflicts with the base. Its
answer to the submit is then the entry's record. flume reads that
outcome from the answer in the same settle, as it reads one from the
inbox, and once it has acted on it confirms it on sluice host's socket
by the key the answer gives, so no later inbox gives it. A
conflict there starts the fix round as any other does, never a wait as
if sluice refused the submission.

A submitted place has no agent left in it, so no agent's quiet runs
those settles. A caller keeping watch over the host runs them: `flume
settle --every <time>`, run on that bound from a timer of the host's or
whatever else keeps time there, settles the places where something is
pending, an agent in them or none, a place whose submission is in flight
among them, and a place that waits on you after sluice refused its
submission, since sluice's records may still decide it. So every
submitted place has its outcome read within the bound
([keeping watch over the host](/guides/places-and-herdr/#keeping-watch-over-the-host)).
A place that waits only on its caller is not read by the watch: a
branch landed by hand while its place waits on you is read at
`flume settle` naming no place and stating no bound, or at your next
command on that place. While no caller keeps watch, flume runs
attended: every command of flume's that acts settles the places where
something is pending first, so a submitted place moves at your next
such command. Status says which of the two holds, under the host's
part.

## When sluice host does not answer

`flume status` waits at most 10 seconds on sluice host for its whole
answer. After that it gives the merge queue's part as flume host last
read it, with its age and why there is none newer, and everything else as
it stands now. A flume host that has read nothing since it started says
that the part could not be read ([`flume
status`](/reference/commands/#flume-status)).

Stopping flume host doesn't wait for sluice host either. The stop ends
each wait on it, and records no refusal for a submission or a take it cut
off. flume host marks each of those at its next start, and the next settle
goes on from sluice's records:

- A submission sluice took in all the same becomes the place's
  submission, and nothing is submitted twice. Where sluice holds none,
  flume host submits the place again.
- A base place's take that sluice made is followed as any take. Where
  sluice holds none, the take is refused, saying that flume host ended
  before the answer, and launches no fix: ask it again with `flume take`.
- Where sluice's records can't be read, nothing changes, and the settle
  after reads them again.

## A base that takes pull requests

Where the base takes its work as pull requests, sluice pushes the
place's branch and opens its pull request, or updates the one open.
Until sluice takes the request in as an entry, its answer names the
pull request and no entry. The request may wait for a review the base
asks for, or for the host that takes the base's requests in. The
submission is then open and waiting, never refused, and the place
waits on nobody. Status names the pull request and says it is not yet
taken in, and sluice takes the request in wherever its queue runs.

Once sluice takes the request in, flume follows the entry it made,
which sluice records as submitted from `pull/<n>` and from the place's
branch. sluice delivers that entry's outcome to the pull request
rather than to the place, so flume reads the landing, the failure or
the conflict from sluice's record of the entry. An outcome the inbox
still holds for the place counts too, and flume acts on whichever
comes first, once. After a fix round flume submits again, sluice
updates the same pull request, and the entry that failed counts for
nothing while the update waits to be taken in.

## Whose outcome counts

flume reads landed, failed and conflicting outcomes from sluice's
record, never from an agent and never from the base's history. A
submission sluice already held for the branch from before the launch
counts for nothing, so a place reusing an earlier place's name never
reads that place's outcome.

Only the place's last submission moves it. Before flume submits a place
again, it reads what became of the submission before. Where that one is
still open, flume keeps its number and its id, and reads it at each
settle until it is decided. The end of each earlier submission, a
landing, a failure, a conflict or a withdrawal, is delivered once, as
`earlier submission 2 failed, submission 3 made since`. It starts no
stage, launches no fix and counts toward no bound. sluice withdraws a
branch's open entry when the branch is submitted again. That withdrawal
is flume's own, and nobody is told of it. An outcome of a submission the
place never made is confirmed, and nobody is told of it either.

Where sluice's records cannot be read, flume does not submit a place
whose last submission has no outcome yet. A submission that is due waits
for the next settle, and `flume retry <place> --submission` is refused
with the words of the read.

## When a place reads submitted

A place's line says `submitted` while flume host asks sluice for the
submission, and then while sluice has it: its entry is open, or its pull
request is not taken in yet.

Where sluice's records answer and hold nothing of the submission, the
place waits on you for `flume retry <place> --submission`. Its words say
what the records hold, as `the merge queue holds nothing of its
submission; the newest entry of its branch, #888, failed`. It is stalled
after five minutes, as any place that waits on you. A read that sluice
does not answer changes nothing.

An open entry of the branch ends that wait, whoever sent it. The entry
becomes the place's submission, and flume follows it to its end. Where
you submit the branch yourself while flume's entry is open, sluice
withdraws flume's. flume delivers that withdrawal and follows yours as
the next submission. Where the newest entry of the branch landed at the
place's own head, the work is over, landed.

flume reads a pull request that sluice has not taken in once five minutes
have passed since the submit or the last read, at a settle and never for
status. A closed or missing pull request, or a draft, has the place wait
on you, and an open one ends that wait. sluice reads no pull request of a
branch submitted by name, so a base place stays `submitted` until its
pull request is taken in.

## What each outcome does

- **Landed.** flume records the landing commit and delivers
  `submission landed <commit>, sent at <commit>` to each recipient,
  since sluice may write the commit anew. Where the base now holds each
  change of the branch and no stage goes on, the work is over and flume
  tidies the place: the worktree goes, and the branch with it. Where the
  branch holds a later change, a stage runs, or a stage that waits on you
  left files it hasn't committed, the place goes on, and flume submits
  its head once its stages are over. That holds for a landing by hand
  too. A base place waits for your `flume retry <place> --submission`
  instead. `flume status <place>` names the commit sent, the commit
  landed and what comes yet.
- **Failed.** flume starts the kind's fix round: the stage the kind's
  last stage names for a failure, `code` for the built-in kinds, with
  sluice's words, naming the failed check, in its prompt. The stages
  after it run again in order, and the place is submitted again once
  the last delivers.
- **Conflict.** The same fix round, with words naming the contested
  files, the entries ahead it conflicts with where sluice names them,
  and the base revision sluice tested against. Where sluice found the
  conflict before any test, that revision is the base's current one.
  The built-in prompts tell the agent to merge that revision into the
  place's branch, resolve each file and commit, never to rebase or
  rewrite a commit already on the branch.
- **Withdrawn** or **refused.** A pull request closed without landing
  counts as refused. flume records the outcome and delivers
  it, and the place waits for you: `flume retry <place> --submission`
  submits it again, and `flume drop <place>` gives it up. While the
  place waits on you after a refusal, flume reads sluice's records of
  its branch at each settle, a watch's among them. A landing there ends
  the work. An entry there that is newer than the submit becomes the
  place's submission: an open one ends the wait, and a decided one is
  acted on.
- **No answer.** Where sluice host gives no answer to a submit, flume
  asks again by itself, after 1, 5, 15 and 30 minutes. It reads sluice's
  records first each time and submits the same submission, so nothing
  lands twice. After five submits with no answer the place waits for you,
  with the last words. `flume status <place>` says when flume asks again.

Each fix round counts toward the kind's bound, three goings-back unless
the last stage sets `max_send_backs`, together with found work from
the last stage where its `on_fail` names a stage before it. Found work
from a last stage that is its own fix round, as fix's and chore's
`code` is, sends nothing back and counts nothing: the place waits on an
answer. Past the bound the place waits on you with the last words, and
a retry starts it again.

## When sluice holds the branch

sluice holds a branch when a check read a file that the tested files do
not hold as the check read it. It blames nobody's work: each submission
that the hold keeps waits, and goes on by itself once a change of the
branch ends the hold. Nothing has ended, so flume leaves the place
`submitted`. It sends nothing back, launches no fix and submits nothing
again.

flume tells each recipient of the place once for the hold, naming the
branch, the check and the file:

```text
submission still waits in the merge queue: main is held, because the check root:format read src/lib.rs, and the tested files do not hold it as the check read it. Nobody's work is blamed. This work goes on by itself once a change of main ends the hold
```

A second submit during the same hold tells nobody again, and a later
hold of the branch is told as a new one. A hold that ended before flume
read it is told to nobody.

flume finds the hold in two ways, and tells of it once whichever comes
first:

- **sluice's notice**, in the inbox of the place's worktree. flume
  confirms it to sluice only once the hold is recorded for the
  recipients, every branch of that inbox could be read, and each outcome
  the inbox gave before it was acted on. Until then sluice gives it
  again.
- **sluice's record** of the submission, which names the hold while it
  stands. Work sent as a pull request, a base place's submission and a
  base place's take have no notice, so flume reads their hold there and
  confirms nothing. A take waits on a hold of the base place's own
  branch, and stays open.

While the hold stands, `flume status` gives it under the submission.

## Branches that land on branches

Work can land on a branch that itself lands: several changes gathered
on one branch, tested there one by one as each lands, and landed on
`main` together once the last is in. In flume that branch is a place's,
a base place: a place whose kind lands and has no stages. It runs no
agent and has no worktree. It is its branch, which sluice makes and
removes at flume's asking, and the state flume holds of it. The same
holds at every depth: a base place's branch can itself be the base of
another base place.

### A kind with no stages

flume carries no such kind. A repository declares one, as here, or a
source on the host or a launch's file does ([a kind with no stages](/guides/kinds/#a-kind-with-no-stages)):

```toml
# .config/flume.toml
[profiles]
merge_queue = "sluice"

[kinds.train]
branch = "train"
lands = true
stages = []
```

flume tells a base place by its kind's shape alone, a kind that lands
with `stages = []`, never by the kind's name, its branch's prefix or
how deep it sits. Its branch is one sluice lands work on, so the
repository's sluice policy names a table for it beside the base's:

```toml
# .config/sluice.toml
[branches."train/*"]

[branches.main]
```

### Launching one, and the places on its branch

```sh
flume launch --kind train --name spring --base main \
  --title "People sign in with a passkey"
```

The title says the goal of the work on the branch, and is [the line the
branch lands under](#the-line-a-place-lands-under).

flume writes the place's state, then has sluice make the branch,
`sluice branch create train/spring --from main --json`, run in the
repository. Nothing else is made: no worktree, no readiness, no agent,
and the place takes none of the host's room. Where sluice refuses the
branch, the launch is refused with sluice's words and leaves nothing.
The place is named as any other, `train--spring`, by the location its
repository's places take, and nothing stands at that location.

Places launched with `--base train/spring` are cut from that branch,
where sluice says it lives, and land on it through sluice, as places
on `main` land on `main`. A fix, a chore or a change runs through as
it would anywhere. A launch on a branch flume holds is refused, naming
the place that holds it, in three cases:

- the branch is a place's that is no base place, since its worktree
  checks the branch out and a landing would move it under the place's
  agent;
- the base place's submission is open, since work landing on its branch
  then would land after the revision sluice is testing;
- the base place's work is over.

A branch no place of flume's holds, your own or one a tool made, takes
launches as any base does.

### Its submission

A base place has no last stage, so nothing submits it on its own. While
a place on its branch is live, the base place waits on them, never
stalled, and status says so. Once every one has landed or been dropped,
it waits on you, and stalls as any wait on its caller does.
You submit it when the branch holds what it should:

```sh
flume retry train--spring --submission
```

The retry is refused, naming them, while a place on its branch is live.
Otherwise flume host asks sluice host to submit the branch by name from
the repository, as this command there would ask it,

```sh
sluice submit main --head train/spring --drive local --no-wait --json
```

since the place has no worktree to submit from. That needs sluice
0.71.0 or later, the first release that takes a branch named as its
head from no worktree. sluice tests the branch merged with what is
queued ahead of it on `main`, as it tests any submission.

### Asking for its merge by a number

A caller that judged the branch at one commit, such as a cloud where a
member approves it, asks for the merge there instead of a retry, by the
id that it launched the base place under and a number that it counts:

```sh
flume merge spring-7 --number 1 --head <commit>
```

flume host submits the branch as the retry does, once, and only while it
stands at that commit, with no place on it live. The same number asked
again is the same request. The request has a status for each thing that
becomes of it: `queued`, then `merged` once it lands, or `blocked`,
`head-changed`, `rejected` or `failed`, with why
([the statuses](/reference/commands/#flume-merge)). flume submits nothing
again for the request: where a fix moved the branch, the request is
`head-changed`, and you judge the new commit and ask under the next
number.

Take the ask back with the same number:

```sh
flume merge spring-7 --number 1 --cancel
```

flume host withdraws the submission from sluice's queue, as this command
in the repository would:

```sh
sluice withdraw 12 --branch main --as operator --json
```

The request is then `canceled`, the base place waits on you, and new work
can be launched on its branch. Where the branch landed first, the request
is `merged`, saying so.

### Where its outcome is read

No inbox gives a base place's outcome, since sluice delivers an inbox
to a worktree. flume reads it from sluice's record of the branch, the
entry `sluice status main --all --json` gives for `train/spring`, at
the settles after the submission, and acts on it once. The outcome
reaches the place's recipients as any end does. A caller keeping watch
moves it as it moves every submitted place.

### Its fixes

A kind with no stages may name its landing fix, the kind its fixes run
as, by `landing_fix`, and how many fixes it runs before its place waits
on you, by `max_landing_fixes`:

```toml
# .config/flume.toml
[kinds.train]
branch = "train"
lands = true
stages = []
landing_fix = "flume/fix@1"
max_landing_fixes = 2
```

`landing_fix` is the fix kind's whole identity, its source and its
version, here flume's own `fix@1`; a kind the repository declares is
named as `repo/<name>@<version>`. flume resolves it when the base place
launches, and refuses the launch where it names no kind it can run as a
fix. Left out, `max_landing_fixes` is three ([a kind with no
stages](/guides/kinds/#a-kind-with-no-stages)). For a base place
whose kind names a landing fix, flume watches its branch against its
base while it waits on you. At each settle, while no place on its branch
is live and its submission isn't open, flume asks sluice for a
forecast, run in the repository:

```sh
sluice submit main --check --head train/spring --json
```

sluice forms the merge it would test, behind everything queued on
`main`, and submits nothing. Status gives the newest forecast.

A forecast in conflict with `main` itself, or a failed or conflicting
submission, launches the fix on the branch at that settle, with no word
of yours. The fix is a place of the kind named, cut from `train/spring`
and landing on it, in the base place's drive. It's named for the base
place and the fix's number, `spring-1`, runs at the base place's
priority and delivers to its recipients. It takes its stream as any
launch that names none does: the host's selectors for its own
repository and kind, else its drive's own stream, else `default`
([a place's stream](/guides/agent-settings/#a-places-stream)), and
never its base place's: the host's selector of
`match = { kind = "fix" }` runs this fix in its stream whatever stream
`train--spring` runs in. Its brief is one line saying what it's for over
sluice's words. For a conflict, that line asks it to merge the revision
of `main` sluice names into the branch first, resolving the files
contested; for a failure, to make the branch pass the checks that
failed.

A conflict that names an entry still queued, one submitted ahead of
the branch, isn't a conflict with `main` itself, so flume doesn't take
`main` in at once. The base place waits on that entry instead, whether a
forecast, a submission or a take found the conflict. While it waits,
flume launches no fix and forecasts nothing. Status gives the wait: each
entry, the branch it's queued on and since when, as `waits on #1205
(bolt/x), queued on main`. Each settle reads each entry by its id from
sluice's record, and nothing else of the queue:

- Once an entry lands, the fix takes the revision of `main` that holds
  it, as the host's copy holds it. Its brief names the entry and that
  revision. Where the branch already holds the landing of each named
  entry that landed, as after sluice's own take, no fix runs, however
  far `main` has moved since. The base place then waits on you to retry
  its submission, with words naming each landing by its commit.
- Once every entry has left the queue and none landed, the base place
  waits on you to retry its submission, with words naming each entry.
  flume submits nothing on its own. A forecast's wait just ends, and the
  next settle forecasts again.

A retry of the submission while the base place waits is taken, and ends
the wait.

flume runs one fix at a time and acts on each forecast and each
submission once. Each fix holds the revision of `main` it was launched
against, and the kind's bound counts the fixes against one revision, a
launch flume could not make among them: a newer revision of `main`
starts a new count. Past the bound at that revision, or once you drop a
fix, the base place waits on you with sluice's words: launch a fix of
your own with `--base train/spring`, or drop the base place. Once a fix
lands, the next forecast decides. Where it's clear, the base place
waits on you to retry its submission, which stays yours.

A base place whose kind names no fix waits on you after a failed or
conflicting submission, with sluice's words: the failed check, or the
contested files and the revision of `main` sluice tested against. To
fix it, launch a fix with `--base train/spring` and those words as its
brief. A conflict's fix merges that revision of `main` into its branch
first, as any conflict's fix does. Once the fix lands on
`train/spring`, retry the base place's submission.

### Taking its base in

A base place falls behind its base as work lands there. You bring that
work onto its branch through sluice, with no agent:

```sh
flume take train--spring
```

flume host submits `main`, by name at the revision where sluice says it
lives, to `train/spring`: it asks sluice host, on its socket, as this
command in the repository would ask it,

```sh
sluice submit train/spring --head main --drive local --no-wait --json
```

sluice forms the merge of `main` onto the branch, runs the branch's
checks and lands it, as it lands any submission. flume waits on none of
it: the answer names the take, its number, the revision of `main` it
took and that it's open. sluice also takes each landing on `main` into
`train/spring` on its own. flume reads every take of the branch,
yours and sluice's alike: each settle reads the newest from sluice's
record of `train/spring`, never an inbox, counts a take it hasn't seen
as the next, and acts on each once:

- A take that lands brings the work of `main` onto the branch, and the
  base place goes on as before.
- A take in conflict, or one that fails, launches the base place's fix
  as a conflicting or failed submission does. Its brief asks it to merge
  `main` into the branch first, resolving the files contested, or to
  make the branch pass the checks that failed. Where the kind names no
  fix, the base place waits on you with sluice's words. While a place on
  the branch is being made or is live, as a take can conflict while a
  change works, the fix waits, and the first settle that finds none
  launches it. No fix is launched for a conflict that's over, one whose
  revision of `main` the branch holds by then. A failure names no
  revision, so where the branch has moved while its fix waited, no fix is
  launched, and the base place waits on you to ask the take again.
- A take sluice refuses or withdraws leaves the base place as it was.
- An open take is followed by its own entry, even once a newer take
  stands: flume acts on that entry's outcome, then counts the newer take
  at the next settle. Where sluice's records hold a later entry but no
  longer this one, the take is refused, saying so: ask it again with
  `flume take`.

A take that doesn't land reaches the place's recipients as an end of
its own, keyed `take/<n>`. While a take is open, yours or sluice's,
flume forecasts nothing of the branch, a retry of the base place's submission is
refused naming the take, and the base place waits on the merge queue
rather than on you. Asking again while one is open answers that take.
The ask is refused for a place that is no base place, while the base
place's submission is open or its fix is live, and once its work is
over. flume never takes a base in on its own: a settle asks no take,
however far behind the branch falls.

### Dropping it, and its tidy

`flume drop train--spring` is refused, naming them, while a place on
its branch is live: drop those first. A landed or dropped base place
is tidied with no worktree to remove and no teardown to run. flume has
sluice remove the branch, `sluice branch delete train/spring --into
main --json`, and never deletes it itself. Where sluice keeps the
branch, holding a submission or work `main` lacks, the answer to the
act that removed the place names it once with sluice's words. While
it stands, a launch that would make the branch again is refused.

## A dropped place leaves the queue

`flume drop <place>` has sluice withdraw the place's submission before
it puts the place away, whether it waits, is under test or has its
landing held. A base place's take is withdrawn the same way. Where the
submission landed in that moment, the drop says that the work is in,
and the place is over because it landed. Where the branch holds a change
past that landing, the place is dropped and its branch is kept.

Where sluice cannot be reached, or takes the submission out only later,
the drop still stands. flume keeps the place, `flume status` says that
the withdrawal is still owed and why, and each settle asks it again.
Once sluice holds nothing of the place, flume tidies it.

## What sluice never does to a place

sluice removes nothing of a place: its worktree and its branch are
flume's to remove, at the tidy, by flume's own judgement of which
commits the base lacks. sluice never moves the place's branch, and
flume moves only that branch, at the launch and at the tidy.
