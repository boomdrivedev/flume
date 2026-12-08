# Design

## Context

The core writes a stage's prompt's sending to held state before it
hands the prompt to the terminal. Where the agent's profile builds
received, as Claude Code's does, it hands it off by the plain send,
holds the sending at the time the terminal answered that it took it,
and reads the agent's receipt within 60 seconds of then; it sends once
more where the first is not received, and reads the stage never begun
when the second is not either. Where the plain send is refused, it
reads the stage never begun at once
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

Every herdr call runs under a bound, ten seconds where the call states
none, and the profile's process ends a call past it. herdr keeps what
it was handed once the call reached its server, whether or not its
answer comes in time. The seam's claim reads a call past its bound as
unknown or a refusal
(`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`);
the herdr profile read every one as a refusal.

## Goals / Non-Goals

**Goals:**

- A sending whose terminal gave no answer within its bound is neither
  sent nor failed: its receipt is read over the same 60 seconds as a
  taken one's, before the prompt is sent again or the stage read never
  begun.
- A start is never both ended and begun: no end is recorded for a
  sending whose outcome is unknown.
- A refusal is still a failed sending, ended never begun at once.

**Non-Goals:**

- The ten-second bound. Lengthening it only moves the load at which the
  same fault shows.
- The reading of the receipt, which stays the agent's own word.
- Rex. Its send types a prompt over several calls, so which late call
  leaves what typed is a question of its own; it reads a late call as a
  refusal until it answers that.

## Decisions

- **The seam's send answers unknown.** `Sent` takes
  `Unknown { why }` beside `Sent` and `Refused { reason }`. Only the
  core can read the receipt, from the agent seam, so the terminal says
  what it knows and the core decides.
  - Not the herdr profile answering sent: that claims a delivery that
    is not known, against the seam's claim that a call past its bound
    is unknown or a refusal.
  - Not the herdr profile reading the pane after a late answer: the
    agent's own word is the reading flume judges a start by
    (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`),
    and the profile would wait on herdr again under the load that made
    it late.
- **The window counts from the late answer.** The core holds the
  sending at the time the send returned, as it holds a taken one at
  its taking. herdr may type the text at any time until its call ended,
  so a window from the sending's making could close before the agent
  records it: on deneb the receipt came 63 seconds after the sending
  was made and 16 after flume stopped waiting.
- **herdr tells a late call from one it could not run.** The profile's
  `Runs` answers `NoAnswer::Late` for a call it ended at its bound or
  could not wait on, and `NoAnswer::NotRun` for one it could not start,
  which asked nothing of herdr. Only the hand-off's calls read the
  difference; every other call reads both as before.
- **Only the prompt's call is unknown.** A hand-off that ends before
  its prompt, its pane not found or its clearing late or refused, typed
  no prompt, so it is refused. A not-ready answer to the prompt typed
  nothing, so its hand-off goes on as before.
- **A message's hand-off reads it alike.** It reads its words'
  receipt after any send not refused, from the time the send returned,
  so a late answer is read there as a sending made, its receipt read
  within 60 seconds and its words sent once more where they are not
  received (`a-message-reaches-a-waiting-agent-or-nothing-at-all`).
- **The watched send reads a late prompt as the turn not seen.** It is
  the answer herdr gives where its own watch saw no turn, and the core
  already reads it as a sending made.

## Risks / Trade-offs

- A prompt herdr never typed, whose call still ran past its bound,
  now waits 60 seconds before its second sending. → The same wait a
  taken prompt that was not received has, and the stage is still never
  begun when the second is not received.
- A start that never begins after two late sendings ends with no
  failure naming herdr's lateness. → Its never-begun end carries the
  screen and the agent's last words, as any not received does.
