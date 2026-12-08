# Design

## Context

The settle's reading of a begun stage (`crates/flume-core/src/end.rs`)
sets `first_quiet` on a quiet agent and `past_limit` on a working one
past its limit
(`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).
An agent whose reading has a part unknown is not quiet
(`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`), and an
agent read waiting while its asking, its own work or its own record is
unknown is not working either. Such an agent fell through both
branches, and nothing recorded or said it. The line reads the held
state alone (`flumes-list-answers-at-once-from-the-held-state`), so it
said `working`.

The incident's agents were read so on chuck-herdr-alpha, whose readings
this place cannot reach. Over the fakes, a run carried on in its session
is judged as any other, so the settle does not pass it over.

## Decisions

1. **The settle records the reading.** `unread_since` on the start is
   set at the first settle that reads the agent not quiet with nothing
   read that makes it so: not working, not asking, no own work. It goes
   at any other reading and at an answer handed to the session. It is
   left out of the JSON while none, as `asking_since` is.
2. **The line says it.** `agent unread` comes after `in conversation`
   and before `working`; a conversation is never read for it.
3. **The log says it once**, at the settle that first reads it,
   naming the parts unread and the agent.
4. **No limit moves.** An agent flume cannot read is not quiet, so its
   stage is never read stuck while it lasts, and its quiet counts from
   the first settle that reads it quiet.

## Considered options

1. Record the unread reading on the start and show it in the line
   (chosen).
2. Count an unread agent's time toward the quiet limit and end its stage
   short. It reads an agent flume cannot read as quiet, which
   `flume-never-ends-an-agent-that-is-not-quiet-unless-forced` forbids.
3. Report an unread agent past its limit as working past it. It says
   the agent works, which flume did not read.
