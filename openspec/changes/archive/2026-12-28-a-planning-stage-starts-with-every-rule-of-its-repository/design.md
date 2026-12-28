# Design

## Context

- `crates/flume-core/src/context.rs` holds what a stage's agent starts with: the list that its kind gives as `context`, in the order of the standing prompt.
- `Engine::claim` (`crates/flume-core/src/start.rs`) runs under the lock of the host's room, so no command may run inside it.

Claims this rests on: `a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@74aadaa081a2`, `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@37d465534f9c`, `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order@5270fd794471`, `flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands@68308b25f726`, `claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`, `flume-defines-no-field-of-the-kind-format`, `each-wait-names-whom-or-what-it-waits-on`, `a-kinds-content-matches-its-locks-hash-at-each-launch`, `code-outside-a-profile-names-no-tool`.

## Goals / Non-Goals

**Goals:** an agent of a stage that asks holds every rule whole or does not start; a stage that does not ask pays nothing; a slow or failing command costs no other place anything.

**Non-Goals:** the goals and the intent's words, the rules that a launch names for its work, and a session's skills and tools. Each is a change beside this one.

## Decisions

1. **The rules are a source of the context.** The repository names `[context.boom] run = ["boom", "rules"]`, read at the default branch, and a stage asks by `{ from = "boom", of = "repository", kinds = ["invariant", "decision", "assumption"] }`. Flume hands the command that entry and reads no word of it but `from`, so it knows nothing of what keeps the rules.
2. **Whole, where the list places it.** The text stands in the standing prompt byte for byte as printed. In Flume's own kinds it stands after the goals and ahead of what differs from work to work.
3. **The command runs under no lock.** `claim` returns `Unclaimed::Context` with what it wants asked, having written nothing. The caller asks and claims again, so the room is judged anew.
4. **A source that cannot be asked makes the stage wait for room,** with no room and no account held. `ContextsUnread`, one memory of flume host, keeps why and when, and the stage asks again after 60 seconds. `RoomWanted::Context` gives the reason.
5. **A start that goes on with a conversation keeps its texts.** It asks no source. It takes the standing prompt that the earlier start recorded, and copies that start's `context.<n>` settings to its own, so status gives the same entries for both. A program that takes no standing prompt gets the text at the head of its conversation's first prompt alone.
6. **Which of Flume's own stages ask.** Propose and verify of `change@14`, since the one plans and the other judges. Their prompts say that a subagent holds no rule, and to hold its work against the rules or name to it each that it must apply.

## Risks / Trade-offs

- [The standing prompt grows by tens of thousands of tokens here] → it is paid once for each session and then read from the prompt cache; a stage that builds does not ask.
- [A command that hangs takes 30 seconds] → the read holds no lock, and a minute passes before the next.
- [A host with no store of the drive starts no such stage] → status gives the command's words, which name what is missing.
- [A program with no standing prompt gets the rules in its first prompt, which its compaction can drop] → status shows its parts as degraded.
