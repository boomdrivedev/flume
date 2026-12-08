# Design

## Context

`a-late-terminal-answer-still-waits-for-the-receipt` added to "A plain
sending counts from its taking" the sending whose terminal gave no
answer within its bound and the sending the terminal refused. The
requirement now holds 826 characters, and `root:specs` refuses any past
500 (`the-gate-validates-specs-strictly`).

## Goals / Non-Goals

**Goals:**

- Every requirement of `stage-runs` holds 500 characters or less, so
  `root:specs` passes.

**Non-Goals:**

- Any change of behavior, of a test or of a scenario's words.

## Decisions

- **Split by the terminal's answer.** The sending the terminal took and
  the one it refused go to "A sending the terminal answers counts from
  its answer": both are read from an answer the terminal gave. The
  sending the terminal left unanswered goes to "A sending its terminal
  leaves unanswered waits for its receipt", as it is the one read from
  no answer. The other way, keeping the unknown sending with the taken
  one and moving the refusal out, leaves the first requirement past 500
  characters and parts the refusal from the taking it is told apart
  from.
- **Removed and added, not modified.** A MODIFIED block keeps every
  scenario the requirement had, and `openspec validate --strict`
  refuses one that drops a scenario. The old requirement is removed and
  the two added, each scenario moved in its words.
- The new requirement names both claims the old one named, as its
  sentence rests on both
  (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`,
  `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

## Risks / Trade-offs

- The archive appends the two requirements at the end of `stage-runs`,
  away from where the old one stood. Their names say what each reads.
