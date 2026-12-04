# Design: an idle agent leaves no stage stuck

## Context

A settle reads a stage stuck once its agent has been quiet past the
stage's limit with nothing delivered and nothing said (`stuck`). Until
now flume recorded a stuck end, sent it to the place's recipients, and
left the stage begun
(`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).
Each quiet spell was an end of its own, keyed by its first quiet
reading. So a place could hang for as long as nobody acted, and its
recipients could get one notice for each spell. The notice said
`read: flume status <place>`, and no notice named the command that
clears the stage.

## Decisions

### A stuck stage ends short in the same settle

The settle that reads a stage stuck ends it short, needing an answer,
in the same settle. The end is flume's own, not an agent's stop-short.
The stage's end records `idle_since`, flume's first reading of the
agent quiet. flume infers no stop-short of the agent's
(`an-agent-stops-short-only-through-flume-with-its-starts-secret`
holds): the words are flume's, and status and the notice say that
flume ended the stage.

The set wait is the stage's quiet limit, its `quiet`, 30 minutes where
it sets none. The quiet limit already runs from flume's first quiet
reading. It starts again when the agent is read not quiet or the head
moves. So a stage that works, commits or asks never reaches it.

The path not taken was a second wait: a stuck notice at the quiet
limit, then an end short some time later. That design sends two
notices for one idle spell, and it adds a setting that no kind needs.

This departs from two claims, and this change proposes a new version
of each:

- `a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`:
  Before, flume reported a stuck stage and ended nothing. Now flume
  ends a stuck stage short. It still ends no agent, and an agent
  working past its limit is only reported.
- `a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short`:
  Before, a stage never ended because its agent went quiet. Now a stage
  also ends short when its agent is quiet past the stage's limit with
  nothing delivered and nothing said. A quiet terminal short of the
  limit, an ended turn or a closed pane still ends no stage.

### One end, one notice

The end short is the one end of the idle spell. The write that ends
the stage records it once, as any end
(`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`),
and flume sends it once to each of the place's recipients. The settle
writes the stage stuck with no end first, so no stuck end is recorded
beside it. A stuck end that an earlier flume recorded stays as it was,
and the next settle ends that stage short. A place that then waits on
its caller past its stall bound is stalled, as after any stop-short
(`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

### The command that clears it

The end's words say that flume ended the stage, name the agent and the
time it was quiet, and name one command: `flume retry <place>`, with
`--stage <stage>` in a statechart place, whose sessions stand side by
side. The retry ends the quiet agent and starts the stage again with a
fresh agent. The notice adds `clear: <command>` before `read: flume inbox`. Every
other end's notice is as before.

### No working agent is ended

Only a quiet agent is read stuck: an agent that is neither working,
asking, nor waiting on work of its own (`quiet`). flume ends the stage
and not the agent
(`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`). As for
an agent's own stop-short that needs an answer, the agent is kept open
for its start's `keep_open` where its terminal hands a running agent
words (`an-agent-that-needs-an-answer-is-kept-open-for-a-time`). An
answer goes on in its session. Once that time passes, the agent is let
go and ended once quiet, as before. Where the terminal hands a running
agent no words, no agent is kept open, as for a stop-short.

The path not taken was to end the agent with the stage. That loses a
session that an answer could carry on, and a quiet agent costs only its
room until its time passes.

### What never ends short this way

A conversation, a stage for review and a hibernating stage are never
read stuck, and nothing here changes that
(`a-conversation-ends-only-on-its-callers-finish`,
`a-plan-stage-ends-on-its-callers-finish-which-accepts-the-newest-plan`,
`a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume`).
A repetition ends short as a stage does, and its end names its group
(`a-repeating-stage-settles-between-repetitions-as-between-stages`).

## Seams

The change reaches no tool. It reads the agent through the agent seam
and the terminal seam, as the stuck reading did, and asks the terminal
seam only whether it hands a running agent words. The core names no
profile (`code-outside-a-profile-names-no-tool`).
