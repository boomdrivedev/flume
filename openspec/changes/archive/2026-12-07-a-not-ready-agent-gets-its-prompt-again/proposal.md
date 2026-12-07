# A not-ready agent gets its prompt again

## Why

On 2026-12-07, twice on chuck-herdr-alpha, a host under a load of 38 to
46 on 16 cores, a code stage ended never begun because herdr answered
`agent_not_ready` to the hand-off of its prompt. The agent still ran in
its pane and would have taken the prompt a moment later. herdr answers
`agent_not_ready` before it types anything, so nothing was sent. On
main (712a8de5), the herdr profile's send and watched send read every
refusal but `agent_prompt_stalled` and `timeout` as a refusal that ends
the stage, `agent_not_ready` among them
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

## What Changes

- **A refusal that types nothing is no sending.** Where herdr answers
  `agent_not_ready` to the call that clears the held input or to the
  prompt, and the agent still runs in its pane, the herdr profile makes
  that call again a second later, within the start's bound from the
  hand-off's first call: the time a start gives its agent to come up,
  120 seconds.
- **The stage is never begun only once the agent has ended, or once
  that bound has passed.** The hand-off is then refused in herdr's
  words, naming which, and the core reports the stage never begun with
  those words, as it does for any refusal.
- **Only a sending that herdr took counts.** The core holds one sending
  for the hand-off, so the refused calls count for none of the two
  sendings that the rule allows. A plain sending is held at the time
  the terminal answered that it took it, as a message's is, so its
  receipt is read within 60 seconds of then.
- Nothing else in the hand-off changes: `agent_prompt_stalled` and
  `timeout` are the turn not seen, and every other refusal ends the
  stage, each in herdr's words.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-profiles`: herdr's send and watched send make a call that
  herdr answers `agent_not_ready` again within the start's bound, while
  the agent runs in its pane.
- `stage-runs`: a plain sending is held at the time the terminal took
  it.

## Impact

- `crates/flume/src/profiles/terminal/herdr/mod.rs`: the send and the
  watched send, and the module's doc.
- `crates/flume/src/profiles/terminal/herdr/tests/hand_off.rs`: the
  hand-off's unit tests, and a fix's code stage driven through the core
  with the herdr profile handing its prompt off.
- `crates/flume-core/src/deliver.rs`: a plain sending's time.
