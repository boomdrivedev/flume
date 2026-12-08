# An unanswered sending is its own requirement

## Why

`a-late-terminal-answer-still-waits-for-the-receipt` grew the
`stage-runs` requirement "A plain sending counts from its taking" to 826
characters, past the 500 a requirement holds
(`openspec/config.yaml`). `root:specs`, `openspec validate --specs
--strict`, fails a warning as an error, so it fails on that requirement
(`the-gate-validates-specs-strictly`).

## What Changes

- "A plain sending counts from its taking" goes, its words and
  scenarios split between two requirements of their own.
- "A sending the terminal answers counts from its answer" holds the
  sending the terminal took and the one it refused, with their
  scenarios.
- "A sending its terminal leaves unanswered waits for its receipt" holds
  the sending whose outcome is unknown, with its scenario.
- No behavior and no code change: each SHALL and each scenario reads as
  it did.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-runs`: one requirement split into two, each 500 characters
  or less.

## Impact

- `openspec/specs/stage-runs/spec.md` alone.
