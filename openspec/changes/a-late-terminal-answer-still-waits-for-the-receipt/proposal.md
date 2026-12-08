# A late terminal answer still waits for the receipt

## Why

On 2026-12-08 on deneb, under a load of about 14, flume 0.48.0 ended the
code stage of `fix--main--a-prompt-sent-through-rex-arrives-as-one-paste`
never begun, although its agent took the prompt and began. The place's
held state and flume's log give the order:

1. At 1796747180 the core wrote the prompt's one sending to held state,
   as it does before it hands a prompt to the terminal.
2. The herdr profile's plain send found the pane, cleared its held
   input and called `herdr agent prompt`. herdr took the text, but its
   answer did not come within the call's ten-second bound, so the
   profile ended the call and answered
   `herdr agent did not answer within 10 seconds`. The send read that
   as a refusal.
3. The core read the refusal as a failed sending: it recorded the
   failure `the terminal did not send … its prompt: herdr agent did not
   answer within 10 seconds`, and at 1796747227 it recorded and
   delivered the end `stage/code/1/never-begun`.
4. At 1796747243 the agent's received record was written: Claude Code
   had taken the prompt herdr typed.
5. At 1796747249 a settle read the receipt and the stage begun after
   all. The end had already gone to the place's recipients, and a
   caller that retried on it was refused, as the agent worked.

The prompt was the call that answered late: a late clearing would have
handed off no prompt, and nothing else sent it, as the start holds one
sending. The fault is in step 2 and 3: a call that does not answer
within its bound has an unknown outcome, and the send read it as "not
sent" (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

## What Changes

- **A sending whose terminal answers late has an unknown outcome.** The
  terminal seam's send answers unknown, in the terminal's words, where
  the terminal gave no answer within its bound once it was handed the
  text. The herdr profile answers so where `agent prompt` gave no answer
  within its bound; its watched send answers the turn not seen.
- **Its receipt is read as a taken one's.** The core holds a plain
  sending whose outcome is unknown at the time it stopped waiting on the
  terminal, and reads its receipt within 60 seconds of then, before it
  sends the prompt again or reads the stage never begun. It records no
  failure and no end for it.
- **A message reads it alike.** A message's words whose send answered
  unknown have their receipt read within 60 seconds of the late answer,
  as words sent do.
- **A refusal stays a failed sending.** A prompt the terminal refused,
  a hand-off that ended before its prompt (the pane not found, the held
  input not cleared, herdr not run), ends the start never begun at once,
  as before.
- The ten-second bound and the reading of the receipt do not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-runs`: a plain sending whose terminal answered late is held
  from the late answer and read as a taken one's.
- `terminal-profiles`: herdr's send answers unknown, and its watched
  send the turn not seen, where `agent prompt` gives no answer within
  its bound.

## Impact

- `crates/flume-seams/src/terminal.rs`: `Sent::Unknown`.
- `crates/flume-core/src/deliver.rs`: a sending whose outcome is unknown
  held from the late answer.
- `crates/flume/src/profiles/terminal/herdr/mod.rs`: a call herdr ran
  and did not answer told apart from one it could not run; the send and
  the watched send read a late prompt.
- `crates/flume/src/profiles/terminal/herdr/tests/hand_off.rs`: the
  profile's late prompt and a fix's code stage through the core.
- `crates/flume-fakes/src/terminal.rs`: the fake's watched send reads
  every outcome of its send.
