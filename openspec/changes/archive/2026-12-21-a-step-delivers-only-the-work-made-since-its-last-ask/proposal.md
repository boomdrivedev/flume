# Proposal

## Why

On 2026-12-19, weir's place `fix--main--a-halted-writes-test-halts-only-once-its-fetch-has-begun` ended code short at head 8a51d706, took the design role's answer in the agent's session, changed `lock.rs`, and ended `delivered` at that same head with `lock.rs` uncommitted, so the work the answer asked for was left behind. An answer leaves a stage's count at its entry (`Kept::carry_on`, `crates/flume-core/src/open_sessions.rs`), `commits` reads a commit past that entry's head (`Engine::delivered`, `crates/flume-core/src/reading.rs`), and no form reads the working tree, so the commit made before the question met the deliverable and the stop check let the agent go quiet.

## What Changes

- **The last ask.** A start's work counts from its last ask: the stage's entry, as its count holds it today, or the newest answer the start took. A retry's prompt is no ask, so a retry still counts what an earlier start of its stage made. A resume keeps its start's last ask.
- **Each ask is written.** At each ask flume writes the branch's head, the time and the lines of `made.jsonl`. For a stage that proposes, it also writes Boom's last log entry. An answer's ask is written on its take before its words are typed, so a commit the agent makes once it takes the answer counts.
- **Every form counts from the last ask.** A commit, a newest commit touching the change, a report's write and a line of `made.jsonl` each count only when made since the last ask. A report may stand uncommitted.
- **A commits deliverable needs a tree that matches its head.** `commits` never counts while a file that git tracks differs from the head, read through the place seam in flume's own process.
- **The stop check keeps the agent at work** until the stage has what it owes since its last ask, naming the deliverable, the head at an answer and each tracked file changed.
- This change counts no versions in Boom. The next change counts a stage's versions by their correlation, past the entry this change writes. It adds no `plan` form, which flume reads in no kind today, and it leaves a command stage's run as it stands.

## Capabilities

### New Capabilities

### Modified Capabilities

- `stage-runs`: a stage ends at its deliverable made since its last ask; an answer moves its start's last ask; a commits deliverable counts only on a tree that matches its head; the stop check names the work owed since the last ask; a retry's prompt is no ask.
- `made-things`: a line counts when written since the stage's last ask, and the end still carries every line since the stage started.
- `proposing-stages`: each ask of a stage that proposes holds Boom's last log entry.

## Impact

- `crates/flume-seams/src/held.rs`: `Ask` and `BoomEntry`; `Counted::boom`; `StartHeld::asked` and `StartHeld::last_ask`; `AnswerClaim::ask`. Each new field reads as none from a document written before.
- `crates/flume-core/src/reading.rs`: `Engine::facts` and `Engine::delivered` read from the last ask, and read the place's tree for `commits`; `Facts` names the tracked files changed.
- `crates/flume-core/src/acts.rs`, `crates/flume-core/src/open_sessions.rs`, `crates/flume-core/src/answer_takes.rs`, `crates/flume-core/src/hibernate.rs`: the answer's ask is read and written on its take, and moved onto its start in the write that records it.
- `crates/flume-core/src/start.rs`: the entry's count holds Boom's last log entry for a stage that proposes, and a resume takes over its start's last ask.
- `crates/flume-core/src/agent_acts.rs`: the stop check's words.
- `crates/flume-conformance/src/engine/`: the scenarios of the deltas, in `stage_runs.rs`, `open_sessions.rs`, `caller_acts.rs`, `hibernation.rs`, `made_things.rs` and `proposing_stages.rs`.
- `site/src/content/docs/guides/kinds.mdx` and `site/src/content/docs/guides/claude-code.mdx`: the deliverables and the stop check.
- No seam gains a call: the tree is the place seam's `read`, and Boom's last entry is the `last` of the claim store's `sends`.
