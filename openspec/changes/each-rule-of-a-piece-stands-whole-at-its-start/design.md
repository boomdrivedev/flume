# Design

## Context

- `Engine::fill` renders a stage's prompt; `{{brief}}` is `PlaceRecord.brief`. `flume prompt` uses the same function.
- `Engine::claim` runs under the host's room lock. `StageClaimed::decide` is asked first with neither the prompt nor the opening read, and answers which it wants read. A conversation that a process still runs already holds a stage in the queue with a reason of its own.
- `Engine::claim_waiting` claims a waiting stage with no second look at the room, since it reads the queue under the same lock.
- flume keeps nothing of what a place's readiness makes, so it has no environment of a place's toolchain (`a-place-is-made-ready-only-by-its-merge-queues-equipping`).
- weir's format names `repository_rules` for a stage, and has no name for the work's own rules. It gives back a state's `params` and each `agents` entry as written, since those are their reader's.
- `boom show <name>@<version>` prints one rule in about 10 ms, and exits 2 with its words where Boom does not hold it.

Claims this rests on: `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@ddf2e0cef787`, which is proposed and whose signature this change's landing waits for, `flume-defines-no-field-of-the-kind-format@6b922a0063c7`, `a-kinds-content-matches-its-locks-hash-at-each-launch`, `a-plan-and-a-brief-name-each-rule-that-their-work-must-keep@954344b7fe88`, `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order@9c6ed3d1c400`, `a-launch-fixes-what-its-place-runs@b2039bb75181`, `a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@fbd08dd92c51`, `each-stage-gets-the-brief-whole-as-its-caller-wrote-it`, `a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `a-launch-answers-without-waiting-on-an-agent`, `an-agents-settings-give-it-its-places-drive`, `code-outside-a-profile-names-no-tool`.

It departs from `flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands@233dbfe3dabc`: flume runs one thing more in a place, the repository's command for a rule. Two later decisions that the person accepted ask for it (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@c8efe00cffdf` and `fbd08dd92c51`). The command reads and judges no work.

It reads `fbd08dd92c51`'s "in the place's toolchain" as the login environment that the steps of a place get, since flume has no other. A repository whose command needs its shell names that shell first, as in `["devenv", "shell", "--", "boom", "show"]`.

## Goals / Non-Goals

**Goals:** the prompt of a stage that asks holds each rule whole or its agent does not start; a stage that does not ask reads none and waits on none; a slow or failing command costs no other place anything.

**Non-Goals:**

- The goals and the intent, every rule for a stage that plans or judges, and a session's skills and tools: three changes beside this one.
- The files that a rule came from, and a piece's mockup. Their rule is not written yet; decision 5 leaves their place.
- Rules for an offer's launch, a role's run or a place for notes. The offer's published schema has no field for them, and the other two are no piece of a plan.
- The prompts of flume's own kinds, the brief of `change@14`'s apply among them: `a-session-holds-only-what-its-stage-names` changes them. This change writes the key alone.
- The key as a field of weir's format. weir can name it beside `repository_rules` later, with no change to what a kind says.

## Decisions

1. **The launch's option is `--rule <name>@<version>`,** given once for each rule: `flume launch --kind change --name x --brief-file b.md --rule a-rule@1f2e3d4c5b6a --rule b-rule@6a5b4c3d2e1f`. Over MCP it is `"rule": ["a-rule@1f2e3d4c5b6a", "b-rule@6a5b4c3d2e1f"]`, named in the singular as `recipient` and `agent` are. Not taken: a file of rules, which a caller must write first; names read out of the brief, which the decision rules out.
2. **What a place keeps.** `Launch` and `PlaceRecord` gain `rules: Vec<String>`, left out of the JSON where empty. It goes in `SettingsFile`, as `title` does, with its row in `homes.rs`. `resolve_launch` checks the form. A word that starts with `-` can be no rule, so a rule is never read as an option of the command. `Engine::launch` looks for a start's secret in the rules as it does in the brief, and `launch_ids.rs` compares the rules with the brief where a launch's id comes again.
3. **The command is read at each start, not kept at the launch.** `Kinds` gains `read_rules(repository) -> RulesRead`: `Read { one: Option<Vec<String>> }` or `CouldNotRead { reason }`, read as `read_binding` reads the default branch. A command mended on the default branch then frees each place that waits on it. `resolve_launch` reads it only for a launch that names rules, to refuse one that no start could serve, and runs nothing.
4. **The place seam runs it.** `Place` gains `answer(place, words, env) -> Answered`: `Printed { text }` or `Not { why }`. The git worktree profile starts the program with its words, through no shell, under the login environment and `env`, in a group of its own, with 30 seconds as a field that a test sets. `run_bounded_read` replaces bytes that are no UTF-8 and gives what it has where a process still holds the pipe, so the profile reads through a form of it that says both. `env` is the stage's drive variables, set to the place's drive, and no variable of an account: `boom` needs the drive, and the command signs in to nothing.
5. **The text in the prompt.** `prompt::rules_text` forms one block from `[RuleText { rule, text }]` and the command's words:

   ```text
   The rules that this work must keep, each whole as this repository keeps it. You hold them from here on. To read one again later, run `boom show <name>@<version>`.

   === Rule 1 of 2: a-rule@1f2e3d4c5b6a ===

   <the text>

   === Rule 2 of 2: b-rule@6a5b4c3d2e1f ===

   <the text>

   === End of the rules ===
   ```

   The command in the first paragraph is the repository's own words, so the core names no tool. What comes later under a rule, its files with a line and a command each, goes between its text and the next line that starts with `===`, as one more field of `RuleText`.
6. **A stage asks.** `work_rules = true` stands in a statechart stage's `params`, beside `repository_rules`, and in an entry of a simple stage's `agents`, the one table of such a stage that is its reader's: `agents = [{ mode = "full", work_rules = true }]`. The profile gives it as `work_rules: bool` of `Stage` and `ChartStage`, false where nothing says it, and a session of a statechart stage takes its stage's. A value that is no boolean fails the declaration, naming the field, and so does the key in an agents table that is no stage's own, since a repository's settings say how an agent runs and not what its stage gets. Not taken: the key on a simple stage's own table, a field of the format that only flume would read; a rule that each stage gets them unless it refuses, which gives a kind's writer what they did not ask for.
7. **Where it stands.** In a stage that asks, the block follows the first `{{brief}}` of the stage's prompt after a blank line. A prompt with no brief, such as verify's, gets the block ahead of its first word: at its end it would stand after a repetition's task group, where only what differs may stand. It is in the prompt and never in the standing prompt, whose bytes are alike for each agent of an intent.
8. **The claim says when it wants the rules.** `StageClaimed` gains `rules: Option<Result<..>>` and `Claimed` gains `ReadRules`, answered once nothing else refuses the start or has it wait, and only where the stage asks, the place names rules and the start does not carry a conversation. `claim` then returns that want with the drive variables, having written nothing and let go of the messages that it claimed. The caller leaves the room lock, reads the rules one after the other up to the first that fails, takes the lock and claims again with what it read:
   - `start_stage` claims again as a stage due to start, so the room is judged anew.
   - `start_waiting` keeps what it read for its own run, and `claim_waiting` reads the queue again and claims the stage only where its turn still stands.
9. **A rule that is not read makes the stage wait for room,** as a stage with no usable account does: its count begins at its entry and its words are kept. The reason lives in one memory of flume host, `RulesUnread`, by place and stage, given to every engine that it builds as `LeaseLapses` is, with the rule, the words and when. No event says it: no published schema has one, and after a restart the next settle reads the rules again. Not taken: `ConversationProcessesRead`, whose words are of a conversation.
10. **The queue's reason.** `RoomWanted` gains `Rule { rule, why }`, given after a conversation's process and before a pause. Such a stage is passed over, so no stage waits behind it. The host's settle tries it again once 60 seconds have passed since the read that failed, when the room that it needs is free. For the cloud's socket it lacks the host's room, as a stage that waits its turn does, since version 4 names no other.
11. **Launches of flume's own.** `launch_fix` passes the base place's rules, since a base place has no agent of its own and its fixes work for the same piece.
12. **Flume's own kinds.** Propose and verify of `change@14` have the key in their `params`, and the one stage of `fix@3` and of `chore@3` in its agent's entry. Those versions are in no release, so they change in place with their hashes, and every earlier version keeps its content.
13. **This repository** names `one = ["boom", "show"]`. A host's `drive_variables` name `BOOM_DRIVE`, by which `boom` finds the drive's store.

## Where the four pieces meet

- `.config/flume.toml` and `Kinds::read_rules`: every rule for a planning stage adds `command` beside `one`, and its field beside `one` in `RulesRead`.
- `Place::answer` and decision 9's wait: that piece runs its command by the same operation and waits by the same reason. Whichever lands first brings them; the other takes them.
- `Engine::fill`: the intent's piece adds a paragraph just before the way to stop short, this one a block after the brief.
- The kinds profile and `change@14`, `fix@3` and `chore@3`: the piece on what a session holds adds its names in the same two places, and changes those kinds' prompts.
- `Launch`, `PlaceRecord`, `SettingsFile` and `launch_fix`: the intent's piece adds its fields beside `rules`.

## Risks / Trade-offs

- [A launch names rules and no stage of its kind asks] → the place starts and its status lists the rules, but no agent gets their text; a kind of the repository's own adds the key to the stage that takes up the work.
- [A rule named with a version that Boom does not hold waits for ever] → status says which rule and why; the caller drops the place and launches it with the right version.
- [Many rules make a long prompt] → a rule is about 850 tokens; the caller names only what binds the work, and 100 is the most.
- [A command that hangs holds one worker of flume host for 30 seconds] → the first rule that fails ends the read, and a minute passes before the next.
- [A host with no store of the drive starts no such stage] → status gives the command's words, which name the drive.
- [`[rules] one` is read at the default branch] → a launch that names rules is refused until it has landed there.
