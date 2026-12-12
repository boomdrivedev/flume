# An agent waiting on its own work is named and reported

## Why

The fix that carries this change is named
`main--a-newer-host-takes-an-older-plugins-stage-end`. Its name came
from a cause that does not hold. On deneb on 2026-12-12, after the
0.52.0 deploy, a change@6 apply stage begun under flume's plugin 0.51.1
stayed begun with its deliverable made. The brief took the plugin's
version for the cause. The 0.52.0 host takes 0.51.1's quiet end: the
Stop hook's settle ask has not changed since 0.51.1, and this agent's
hooks ran the 0.52.0 binary at the path the deploy replaced
(`design/research/an-older-plugins-stage-end-2026-12-12.md`). So this
change adds no test and no claim about an older plugin's acts.

What held the stage was the agent's own work. Claude Code moved a Bash
call into the background at its two-minute bound. The call hung for
sixteen hours, until it was killed. An agent whose own work runs is not
quiet (`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`),
so flume did not end the stage, as its rules say. But it said so
nowhere that a person reads. Status printed the agent `waiting` and the
plugin's version, and gave its own work only as `own_work` in the JSON
form. No settle logged it, and no recipient heard of it.

boomdrive-ops, who wrote the brief, ruled on 2026-12-12: status's agent
line names the agent's running own work, each background task Claude
Code holds for it with its id, its command's description and how long
it has run, in the text form and in `--json`; and a stage whose agent
has gone past its limit on its own work is reported once to the place's
recipients, the way an agent working past its limit is, naming the task.

No claim said that flume reports own work that holds a stage. This
change proposes one to Boom,
`flume-names-the-own-work-that-holds-an-agent-and-reports-it-past-the-limit`,
resting on the stop check's claim,
`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`
and `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`.

## What Changes

- **The agent seam names the tasks of its own work.** A profile that
  reads own work from its program's record may give each task of it
  that runs: its id, its description and when it started. A profile
  that names none gives none.
- **The Claude Code profile names each background task.** Each task of
  its own work, a shell or an agent its transcript shows started and
  not finished, is named by its task's id, with the description of the
  call that started it and that call's time.
- **Status names the agent's own work.** The agent's answer gives
  `own_tasks`, each with `id`, `description`, `since` and `running`,
  how long it has run when status was read. The person's form says
  `waiting, its own work running` on the agent's line, and gives a
  line for each task:
  `own work: the task <id> (<description>), running <age>`.
- **A settle reports an agent waiting on its own work past its limit,
  once.** A settle that reads a live start's agent waiting on its own
  work keeps since when it first read it so. At or past the stage's
  working limit, counted from the latest of that reading, the stage's
  beginning, the last answer its agent took and the head's last move,
  the settle records an end of the place, `of` `own_work`, keyed
  `own-work/<stage>/<start>`, naming each task. It is delivered to each
  of the place's recipients as every end is. Its notice says
  `<stage> agent waiting on its own work past its limit: <tasks>, so flume neither reads it quiet nor ends it`.
- No limit moves. An agent waiting on its own work stays not quiet, and
  is never read stuck or ended
  (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-runs`: an agent waiting on its own work past its limit is
  reported once to the place's recipients.
- `seam-contracts`: the tasks of an agent's own work, the held end of
  an own-work report and its key, and since when a start's agent was
  read waiting on its own work.
- `place-status`: status names an agent's own work and each task of it.
- `agent-profile`: the Claude Code profile names each task of its own
  work.

## Impact

- `crates/flume-seams`: `OwnTask`, `Agent::own_tasks`,
  `EndOf::OwnWork`, `EndKey::OwnWork`, `StartHeld::own_work_since`.
- `crates/flume-fakes`: the fake agent's scripted own tasks.
- `crates/flume-core`: the reading's own tasks, the settle's report,
  its words, and status's `own_tasks`.
- `crates/flume`: the Claude Code profile's tasks from the transcript,
  and the person's form of status.
- `crates/flume-conformance`: end-delivery and status scenarios.
- `site/`: the end's key, its held form and status's lines.
