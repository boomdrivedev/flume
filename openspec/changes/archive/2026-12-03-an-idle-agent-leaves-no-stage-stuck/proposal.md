# An idle agent leaves no stage stuck

## Why

An agent can go idle without delivering and without stopping short.
flume then reads its stage stuck and tells the place's recipients, but
the stage stays begun. The place hangs, and someone has to stop the
agent and retry by hand. When the agent flickers awake and goes quiet
again, each quiet spell is a new stuck end, and the recipients get a
notice for each one. None of these notices names the command that
clears the stage.

## What Changes

- **A stuck stage ends short.** When a settle reads a stage stuck (its
  agent quiet past the stage's limit with nothing delivered and nothing
  said), the settle ends the stage short in flume's own words, needing
  an answer. The place then waits on its caller, as for any stop-short.
  The set wait is the stage's quiet limit: its `quiet`, 30 minutes where
  the stage sets none.
- **One notice, with the command that clears it.** The end short is the
  one end of the idle spell. It goes once to each of the place's
  recipients. Its words name the agent and the time it was quiet, and
  its notice adds `clear: flume retry <place>`. In a statechart place
  the command names the stage with `--stage`. The end carries what a
  stuck end carried: the agent's last words and the commits since the
  start.
- **No working agent is ended.** Only a quiet agent is read stuck. As
  for an agent's own stop-short, the agent is kept open for the answer
  for its start's `keep_open`, where its terminal hands a running agent
  words. An answer goes on in its session. The retry that clears the
  stage ends the agent only once it is quiet.
- **The end says flume ended it.** The stage's end keeps `idle_since`,
  flume's first reading of the agent quiet. Status, the inbox and the
  notice tell this end apart from an agent's own stop-short.

Conversations, stages for review, hibernating stages, and agents that
ask or wait on work of their own are never read stuck, and so never end
short this way.

## Capabilities

### Modified Capabilities

- `stage-runs`: a stuck stage ends short in flume's words, with one
  notice that names the command that clears it.
- `account-pools`: a stage under no account whose agent stops at a
  usage limit ends short this way.
- `seam-fakes`: the fake clock's quiet limit ends the stage short.

## Impact

- `crates/flume-seams/src/held.rs`: `StageEnd` gains `idle_since`.
- `crates/flume-core/src/end.rs`: the settle that reads a stage stuck
  ends it short.
- `crates/flume-core/src/ends.rs`: the end's words, its notice's
  `clear:` command, and its words in status and the inbox.
- The conformance suite: a regression scenario for the one notice, and
  the stuck scenarios read the end short.
- The site: the guides and references that say flume ends no stuck
  stage.
- Boom: new versions of
  `a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`
  and
  `a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short`.
