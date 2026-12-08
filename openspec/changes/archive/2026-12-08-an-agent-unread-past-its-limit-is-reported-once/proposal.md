# An agent unread past its limit is reported once

## Why

On chuck-herdr-alpha two places' code runs, carried on after an answer
in their agents' sessions, sat 13 and 24 hours with agents flume read
neither quiet nor working, and no recipient heard of them. flume now
records since when it reads such an agent, says so in its log once and
in the place's line while it lasts. A line and a log alone reach no
recipient (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

The design role's ruling on
`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`
(version `a90a42c7d2ab`): past the working limit, flume reports an agent
it cannot read once to the place's recipients, as it reports an agent
working past the limit, and the report says what flume could not read
of the agent. The agent stays not quiet, so it is never read stuck and
never ended (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

## What Changes

- **An unread report is an end.** A settle that reads a live start's
  agent unread, neither quiet nor working, asking or waiting on work of
  its own, a part of it unread, past its stage's working limit records
  an end of the place, `of` `unread`, with the stage, the start's
  number, since when the agent was read unread and what flume could not
  read of it. The working limit runs as it does for an agent working
  past it: from the latest of the stage's beginning, the last answer its
  agent took in its session and the head's last move.
- **Once per start.** Its key is `unread/<stage>/<start>`, so a start
  records it once however many settles read its agent unread, and a
  reading that clears the agent before the limit records none.
- **It is delivered as every end is.** It is owed to each of the place's
  recipients and handed over as a notice, the inbox and a wait hand
  every end over. Its notice says
  `<stage> agent unread past its limit: flume cannot read <what>, so it neither reads it stuck nor ends it`.
- The line and the log stay as they are. No limit is lengthened or
  shortened, and no agent flume cannot read is read quiet, stuck or
  working past its limit, or ended.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-runs`: an agent unread past its working limit is reported once
  to the place's recipients.
- `seam-contracts`: the held end of an unread report and its key.

## Impact

- `crates/flume-seams/src/held.rs`: `EndOf::Unread`, `EndKey::Unread`.
- `crates/flume-core/src/end.rs`: the settle records the report.
- `crates/flume-core/src/ends.rs`: the report's words.
- `crates/flume-conformance`: two end-delivery scenarios.
- `site/`: the end's key and its held form.
