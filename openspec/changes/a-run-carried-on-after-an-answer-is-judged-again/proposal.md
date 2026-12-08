# A run carried on after an answer is judged again

## Why

On chuck-herdr-alpha, under flume 0.48.0 and herdr, two places' code
run 1 ended short needing an answer, was answered by a retry with words
that carried it on in its agent's session, worked a few minutes and went
idle in herdr. Thirteen and twenty-four hours later each start still
read begun and live, `first_quiet` null and `past_limit` false, and the
place's line said `working`. No stuck end and no past-limit report went
out.

The settle judges such a run as any begun run. Over the fakes, a code
agent answered in its session through its deliver part, working five
minutes and then quiet with nothing delivered, is read quiet from then
by the watch's settles and ended short at its limit. The settle sets
`first_quiet` when it reads the agent quiet with nothing delivered,
ends the stage when it reads it quiet with its deliverable made, and
sets `past_limit` when it reads it working past its limit with nothing
delivered. Neither being set, and the stage not ended, means no settle
read the agent quiet, and none read it working with nothing delivered.
The incident host's readings are out of this place's reach. What the
settle can read so, besides an agent at work or waiting on work of its
own, is an agent with a part unread: such an agent is not quiet
(`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`), so its
stage is rightly never read stuck. But the line read it `working`, the
held state kept no trace of the reading, and nothing but a live status
said that flume could not read the agent.

## What Changes

- **A carried-on run is pinned.** A conformance scenario carries a code
  run on after an answer in its session, through its deliver part, and
  shows it read quiet from its first quiet reading and ended short in
  flume's words at its 30-minute limit by the watch's settles, its
  agent kept open and not ended.
- **An agent flume cannot read is said so.** Each settle that reads a
  begun stage's agent neither quiet nor working, asking or waiting on
  work of its own, a part of it unread, records on its start since when
  it has read it so, `unread_since`, and clears it at any other reading
  and at an answer handed to its session. flume's log says so once,
  naming what it could not read.
- **The line says `agent unread`.** A live start whose `unread_since`
  stands reads `agent unread` in place of `working`. Status still names
  what flume could not read. Under the printed command, which reads no
  agent's state, a begun agent's line reads `agent unread`, as
  `flume hook status-line` then prints it.
- No limit is lengthened or shortened, and no agent flume cannot read is
  read quiet, stuck or past its limit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-runs`: the carried-on run's scenario, and an agent flume
  cannot read is recorded and said so.
- `place-line`: `agent unread` before `working`.
- `seam-contracts`: a start holds since when its agent was read unread.

## Impact

- `crates/flume-seams/src/held.rs`: `StartHeld::unread_since`.
- `crates/flume-core/src/end.rs`, `reading.rs`, `line.rs`,
  `open_sessions.rs`: the reading recorded, logged, shown and cleared.
- `crates/flume-conformance`: two scenarios.
- `crates/flume/tests/profiles/hooks.rs`: the status line of a code
  agent under the printed command reads `agent unread` once begun.
- `site/`: the held start's field and the line's word.
