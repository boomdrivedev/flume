# Proposal

## Why

change@6's apply agents put design questions for their caller in a found-work stop, `flume needs --found --to <role>`. By the kind, found work at apply goes straight back to propose with no answer, while status words the end "asking <role>", so the caller reads a question that no answer can reach. afterthought-design saw it on change--mac-studio-is-a-second-boomdrive-host, and boomdrive's places hit it on 2026-12-11. The design ruled the fix, relayed by boomdrive-planner.

## What Changes

- **change@6's apply and verify prompts say which stop asks.** A question only the caller can settle, a design choice, a ruling or a fact outside the repository, is a stop that needs an answer: the place waits on it, its agent kept open (`an-agent-that-needs-an-answer-is-kept-open-for-a-time`). Found work is only for what the stage it goes back to settles itself: propose for apply, and apply for verify. change@6's `kind.toml` and its transitions are unchanged.
- **Status words a found-work end as handed to its role.** Where a stop-short that found work named a role, the person's form of status, the inbox and a session's words give it as `handed to <role>`. A stop-short that needs an answer still gives `asking <role>`. The JSON form is unchanged: it gives the role as the end's `addressee` and the stop-short's `needs`.
- **The other kinds stay as they are.** fix@2's and chore@2's code prompts say no more of found work than the way to stop short, which flume fills for every stage alike. Their one stage has none before it, so their found work waits on an answer, and the status words above hold for them too. flume ships no plan kind.

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: a requirement that change@6's apply and verify prompts give a question only the caller can settle as a stop that needs an answer, and found work only for what the stage before settles itself.
- `place-status`: a requirement that status gives the role a found-work stop-short named as handed to, and the role a needs-an-answer stop-short named as asked.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@6/prompts/apply.md` and `verify.md`.
- `crates/flume-core/src/answer.rs`: one function that words the role a stop-short named, by what the stop-short says.
- `crates/flume/src/commands/print.rs`: a stage's line, a waiting place's line in the inbox, and a stall's words.
- `crates/flume-core/src/wait.rs`: `session_words`.
- `crates/flume/tests/profiles/kinds_weir.rs`, `print.rs`'s and `wait.rs`'s unit tests: each new test fails on main.
- `site/src/content/docs/guides/callers-and-holds.md` and `site/src/content/docs/guides/kinds.mdx`.
- No seam, no profile, no held state and no JSON form changes.
