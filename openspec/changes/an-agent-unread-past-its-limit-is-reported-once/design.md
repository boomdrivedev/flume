# Design

## Context

The settle's reading of a begun stage (`crates/flume-core/src/end.rs`)
keeps `unread_since` on a start whose agent it reads neither quiet nor
working, asking or waiting on work of its own, a part of it unread, and
says so in flume's log once and in the place's line. Neither reaches a
recipient. Every report that reaches a recipient is an end of the place
(`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`):
a stage's end, a submission's outcome, a take, a stall, a drop or a
done, each recorded once by its key in the held state's `ends`, and
delivered by the settle's record of deliveries and its hand-overs,
whatever its kind.

## Decisions

1. **The report is an end of its own, `EndOf::Unread`.** It holds the
   stage, the start's number, `since`, the start's `unread_since`, and
   `unread`, what flume could not read, in the words status names them.
   An end is the one thing flume owes a recipient and hands over, so the
   report goes to each recipient, is collected by the inbox or a wait,
   and is confirmed by its key, with no path of its own.
2. **Its key is the stage and the start alone**, `unread/<stage>/<start>`,
   held as `unread <stage> <start>`. So it is recorded once per start,
   however often its agent is read unread, cleared and read unread again
   (`a report for each reading of one start's agent as unread` breaks
   the ruling). A stage's name may hold `/`, so the key reads its start
   from its last part.
3. **The limit is the working limit**, read as for an agent working past
   it, from the latest of the stage's beginning, the last answer its
   agent took in its session and the head's last move. The settle that
   reads the agent unread at or past it records the report. A reading
   that clears the agent before it leaves nothing to report.
4. **Its recipients are the place's.** It names no role and is no stall,
   so it goes to the recipients the launch named.

## Considered options

1. An end of its own, keyed by start (chosen).
2. A stage end, `stage/<stage>/<start>/begun`. A stage's key names the
   state a start ended in, and this start has not ended; every reader of
   a stage's end would read the stage over.
3. A field on the start, like `past_limit`, shown in status. Status
   reaches no recipient, which is what the ruling asks the report to do.
