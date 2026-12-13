# Design

## Context

A settle's reading of a begun stage (`crates/flume-core/src/end.rs`)
ends a delivered stage only once its agent is quiet. `AgentReading::quiet`
holds the agent not quiet while its own work runs, as the stop check
holds it
(`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`).
For a delivered stage, the settle clears the quiet count and does
nothing more. A stage is reported working past its limit only while its
agent is read `working`, and unread only while a part of it is unread.
So an agent read `waiting` with its own work running is reported
nowhere, however long it waits.

The Claude Code profile reads own work from the transcript
(`crates/flume/src/profiles/agent/claude/transcript.rs`): a tool result
with `backgroundTaskId`, or an agent call `async_launched`, with no
`<task-notification>`, `KillShell` or `TaskStop` for its id. The call
that started the task holds its `description` in its input, and its
record holds its time.

Every report that reaches a recipient is an end of the place
(`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).
The unread report, `EndOf::Unread`, is the nearest one: one end for each
start, keyed by stage and start, recorded at or past the working limit.

## Decisions

1. **The seam gives the tasks, beside the reading.** `Agent::own_tasks`
   gives each task of the agent's own work that runs, `OwnTask { id,
   description, since }`. It defaults to none, so a profile that cannot
   name its tasks, or reads own work from the terminal, gives none. The
   core asks for the tasks only where the profile builds own work and
   reads it running, so no other reading asks the seam more.
2. **`since` is the starting call's time.** The task ran from when its
   call started, not from when Claude Code moved it into the
   background. A time the transcript does not give, or RFC 3339 cannot
   read, is none, and status gives no `running` for it.
3. **Status gives `running` at its read.** Status's answer gives each
   task's `since` and `running`, read against the host's clock when
   status reads the place, as the copy's age is given. The person's form
   prints the age as an account's reading prints its age.
4. **The report is an end of its own, `EndOf::OwnWork`.** It holds the
   stage, the start's number, `since`, when a settle first read the
   agent waiting on its own work, and `tasks`, the tasks the reading
   named. Its key is `own-work/<stage>/<start>`, held as
   `own work <stage> <start>`, so it is recorded once for each start. A
   stage's name may hold `/`, so the key reads its start from its last
   part, as an unread report's key does.
5. **The limit counts from the wait.** The working limit of an agent
   waiting on its own work runs from the latest of when a settle first
   read it so, the stage's beginning, the last answer its agent took and
   the head's last move. Counted from the stage's beginning alone, an
   agent that worked 40 minutes and then waited on a test run in the
   background would be reported at the first settle of its wait. The
   start keeps `own_work_since` as it keeps `unread_since`. Any other
   reading clears it, and a later wait counts afresh.
6. **Waiting on own work is the agent read `waiting`, asking no one, its
   own work running.** An agent read working is the working limit's.
   One read asking waits on a person. One with a part unread is the
   unread report's. A conversation is never reported, as it is never
   reported working past its limit.
7. **Its recipients are the place's.** It names no role and is no
   stall.

## Considered options

1. An end of its own, keyed by start, with the limit counted from the
   wait (chosen).
2. `past_limit` set for an agent waiting on its own work, shown in
   status. Status reaches no recipient, which the ruling asks of the
   report.
3. The limit counted from the stage's beginning, as the unread report
   counts it. That reports ordinary background work at once for a long
   stage.
4. flume ending the background task. flume ends no agent that is not
   quiet unless forced
   (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`), and a
   task is the agent's.
