# Proposal

## Why

change@6's apply agents put design questions for their caller in a found-work stop, `flume needs --found --to <role>`. By the kind, found work at apply goes straight back to propose with no answer, so the caller reads a question that no answer can reach. The design ruled that a question only the caller can settle is a stop-short that needs an answer, and found work is only what a stage before settles itself (`a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`). change@6 is released and keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`), so the prompts' words go into change@7 before its release. The status half lands on main in its own fix, `a-change-asks-its-caller-by-a-stop-that-needs-an-answer`.

## What Changes

- **change@7's apply and verify prompts say which stop asks.** A question only the caller can settle, a design choice, a ruling or a fact outside the repository, is a stop that needs an answer: the place waits on it, its agent kept open (`an-agent-that-needs-an-answer-is-kept-open-for-a-time`). Found work is only for what the stage it goes back to settles itself: propose for apply, and apply for verify.
- change@7's `kind.toml`, its transitions and its propose prompt are unchanged; change@1 to change@6 keep theirs.

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: a requirement that change@7's apply and verify prompts give a question only the caller can settle as a stop that needs an answer, and found work only for what the stage before settles itself.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@7/prompts/apply.md` and `verify.md`.
- `crates/flume/tests/profiles/kinds_weir.rs`: two tests, each failing before the prompts' words.
- `site/src/content/docs/guides/kinds.mdx`.
- No seam, no profile, no code, no held state and no JSON form changes.
