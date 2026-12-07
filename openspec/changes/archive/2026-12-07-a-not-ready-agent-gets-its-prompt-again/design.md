# Design

## Context

The core sends a stage's prompt once the agent said it started, waits
and is not asking. It writes the sending to held state before it makes
it, then hands it to the terminal: by the plain send where the agent's
profile reads received, as Claude Code's does, and by the watched send
where it does not (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).
The herdr profile's two sends each clear the held input with
`agent send-keys <pane> ctrl+c`, then call `agent prompt`. Every refusal
of either call but `agent_prompt_stalled` and `timeout` refused the
hand-off, and the core read the stage never begun.

herdr reads a program's readiness on its own, from its screen and its
integration, and under load it can lag behind the program's own word
that it started. Its `agent_not_ready` comes before it types anything.

## Goals / Non-Goals

**Goals:**

- A call that herdr answers `agent_not_ready` is made again while the
  agent still runs in its pane, within the time a start gives its agent
  to come up.
- The stage is never begun only once the agent has ended or that time
  has passed, with herdr's words.
- Only a sending that herdr took counts toward the two sendings.

**Non-Goals:**

- Any other answer of herdr's: `agent_prompt_stalled` and `timeout` stay
  the turn not seen, and every other refusal still ends the stage.
- A notice to a recipient's session (`send_to`), which reads the
  session's state before it types and refuses one that does not wait.
- rex, whose sends name no such refusal.

## Decisions

- **The herdr profile makes the call again, in the call.** The profile
  owns the bound and the reading of the pane: its start bound,
  `START_TIMEOUT`, is the time its open gives the agent to come up, and
  the same profile's open already asks `agent start` again while herdr
  answers that the pane's terminal cannot take its line yet. The retry
  is one helper, `when_ready`, which both sends use for both calls.
  - Not a refusal of a new kind that the core makes again at a later
    settle: the seam's `Sent` and `SentWatching` would take a variant
    that every terminal and every caller reads, and the core would need
    the terminal's bound and a time held across settles.
- **The bound runs from the hand-off's first call.** Each hand-off gets
  the whole 120 seconds, however long the open took, since herdr's
  lag comes after its own start read the agent up.
- **A second apart, the pane found again first.** Before each new call
  the profile finds the pane again by the agent's herdr name, as every
  operation does, and reads its state: a pane gone, or one read
  stopped, ends the hand-off at once, naming that the agent has ended.
  A pane read unknown still runs.
- **The held input is cleared once.** A ctrl+c that herdr took is never
  sent again in the hand-off, since a program can read a second ctrl+c
  as its exit. A ctrl+c that herdr refused typed nothing, and is made
  again.
- **A plain sending is held at its taking.** The core holds the sending
  it wrote before the hand-off at the time the plain send answered, as
  the message's hand-off already holds a plain sending, so a prompt
  that herdr took late is read back within 60 seconds of its taking,
  and no second sending interrupts the turn it began. A watched sending
  keeps the time it was made, since herdr's watch reads its turn from
  its taking, and the core's timing of `agent_prompt_stalled` and
  `timeout` does not change.
- **The hand-off can hold its caller for the bound.** A settle or a
  launch that hands a prompt to an agent herdr reads not ready waits on
  herdr for up to 120 seconds, as the open already waits on herdr for
  the agent to come up, and as the watched send waits on the turn.

## Risks / Trade-offs

- A settle that waits on a not-ready agent holds the place's other work
  for up to the bound. → It happens only where herdr refuses, and it is
  the bound the open already takes.
