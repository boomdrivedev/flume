# Proposal

## Why

change@6's apply agents put design questions for their caller in a found-work stop, `flume needs --found --to <role>`. By the kind, found work at apply goes straight back to propose with no answer, while status words the end "asking <role>", so the caller reads a question that no answer can reach. afterthought-design saw it on change--mac-studio-is-a-second-boomdrive-host, and boomdrive's places hit it on 2026-12-11. The design ruled that a question only the caller can settle is a stop-short that needs an answer, found work is only what a stage before settles itself, and status words a found-work end as handed on, not as asking (`a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`).

## What Changes

- **Status words a found-work end as handed to its role.** Where a stop-short that found work named a role, the person's form of status, the inbox and a session's words give it as `handed to <role>`. A stop-short that needs an answer still gives `asking <role>`. The JSON form is unchanged: it gives the role as the end's `addressee` and the stop-short's `needs`.
- **The site's guide says which stop-short asks.** A question only the caller can settle is a stop-short that needs an answer, never found work.

## Capabilities

### New Capabilities

### Modified Capabilities

- `place-status`: a requirement that status gives the role a found-work stop-short named as handed to, and the role a needs-an-answer stop-short named as asked.

## Impact

- `crates/flume-core/src/answer.rs`: one function that words the role a stop-short named, by what the stop-short says.
- `crates/flume/src/commands/print.rs`: a stage's line, a waiting place's line in the inbox, and a stall's words.
- `crates/flume-core/src/wait.rs`: `session_words`.
- `print.rs`'s and `wait.rs`'s unit tests: each new test fails on main.
- `site/src/content/docs/guides/callers-and-holds.md`.
- No seam, no profile, no kind, no held state and no JSON form changes.
