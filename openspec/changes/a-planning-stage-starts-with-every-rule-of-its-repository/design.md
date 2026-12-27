# Design

## Context

- The one standing text today is `Settings.instructions`. `Claude::command` (`crates/flume/src/profiles/agent/claude/mod.rs`) writes it to the start's own `standing-prompt.md` and names it by `--append-system-prompt-file`. The profile of every other program (`profiles/agent/common.rs`) builds no `Part::Instructions`.
- `Engine::claim` (`crates/flume-core/src/start.rs`) runs under the lock of the host's room. It asks `StageClaimed::decide` (`machine/asks/runs/starts.rs`), which writes nothing and answers what it wants read next: `ReadPrompt`, then `ReadOpening`. `Engine::claim_waiting` (`room.rs`) claims each stage that waits for room.
- weir at the pinned revision reads `repository_rules` into `weir_kinds::Stage` and into the params of a statechart's agent stage, both `bool`. It refuses a value that is no boolean. `map_stage` and `map_chart_stage` of the kinds profile drop it.
- `boom rules` of 0.48.1 prints 113,446 characters for this repository in about a second, alike byte for byte from run to run. In a folder of no repository, and with no store of the drive, it exits 2 with its words on standard error.
- Three changes beside this one are built or being built on branches of their own, and none has landed. Two of them hold parts that this one needs.

Claims this rests on: `a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@fbd08dd92c51`, `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order@9c6ed3d1c400`, `a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work@e7ad782b9aa7`, `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@c8efe00cffdf`, `flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands@233dbfe3dabc`, `claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own@2dcfb2fe7aec`, `flume-defines-no-field-of-the-kind-format@6b922a0063c7`, `a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch@8f733901567c`, `each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`, `a-start-holds-room-only-while-its-agent-lives@32dbe84fee31`, `an-agents-settings-give-it-its-places-drive`, `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`, `a-kinds-content-matches-its-locks-hash-at-each-launch`, `status-reads-each-fact-where-it-lives-and-changes-nothing`, `flumes-reads-start-no-git-process`, `code-outside-a-profile-names-no-tool`.

One reading of a claim: `fbd08dd92c51` has the command run "in the place's toolchain". Flume holds no environment of a place's toolchain, since the merge queue's equipping makes a place ready and Flume keeps nothing of it (`a-place-is-made-ready-only-by-its-merge-queues-equipping`). So the command runs under the login environment, as the steps of a place do. A repository whose command needs its shell names that shell first, as in `["devenv", "shell", "--", "boom", "rules"]`.

## Goals / Non-Goals

**Goals:** an agent of a stage that asks holds every rule whole or does not start; a stage that does not ask pays nothing; a slow or failing command costs no other place anything.

**Non-Goals:**

- The goals, the intent's words and a stage's standing instructions; the rules that a launch names for its work, with `--rule` and `work_rules`; a session's skills and tools. Each is a change beside this one.
- The prompt files of flume's own kinds. The words on subagents come from the core (decision 9).
- Kinds of other sources. Their writers add the key.
- A newer text for a session that runs. An amendment brings it a changed claim.

## Decisions

1. **Two seams take the shared parts as they stand on the branches beside this one,** file for file, so that git merges them with no conflict. At `d7e374512e`, from which this change is built, each of these files differs from the commit named by the shared part alone:

   | Part | Commit | Files |
   |---|---|---|
   | `Place::answer(place, words, env) -> Answered`, 30 seconds, no shell, whole UTF-8 or why not | `b288cb26c8` | `crates/flume-seams/src/place.rs`, `crates/flume-fakes/src/place.rs`, `crates/flume/src/host/process.rs`, `crates/flume/src/profiles.rs`, `crates/flume/src/profiles/place/git_worktree/mod.rs`, `crates/flume/tests/profiles/place_git_worktree.rs`, `crates/flume-conformance/src/suite.rs` |
   | `Agent::command` takes `standing: Option<&str>` after `settings`, and passes it in place of `settings.instructions` | `e791b6e02d` | `crates/flume-seams/src/agent.rs`, `crates/flume-fakes/src/agent.rs`, `crates/flume/src/profiles/agent/claude/mod.rs`, `crates/flume/src/profiles/agent/common.rs`, `crates/flume-conformance/src/seams/agent.rs`, `crates/flume/tests/profiles/agent_claude.rs`, `crates/flume/tests/profiles/agent_common.rs`, `crates/flume/tests/profiles/tools/terminal_herdr.rs`, `crates/flume/tests/profiles/tools/terminal_rex.rs` |

   `git checkout <commit> -- <files>` takes them. Accepted claims ask for both parts, and neither part holds anything of the claims that wait for a signature. Not taken: merging those branches, whose landings are held; writing the parts anew, which makes two of each.
2. **The repository's command.** `flume_seams::kinds` gains `RulesRead`, `Read { command: Option<Vec<String>> }` or `CouldNotRead { reason }`, and `Kinds` gains `read_rules(repository) -> RulesRead`, whose default could not read. The weir profile reads it where `binding_held` reads the binding: the default branch as the host's copy holds it, in flume's own process. `binding_on` splits, so that one function finds the revision and the text for both. `[rules]` takes `command` and `one`; `one` is the accepted name for one rule's command, and this change does not read its value. It is read at each start, so a command mended on the default branch frees each stage that waits on it.
3. **A stage asks.** `Stage` and `ChartStage` of `flume-seams` gain `repository_rules: bool`, serde default false and left out where false, so a place launched before reads as one that does not ask. `map_stage` and `map_chart_stage` take weir's value. A session's declared stage takes its `ChartStage`'s.
4. **What a start gets.** A new module `crates/flume-core/src/rules.rs` holds:
   - `RulesWanted { place, env }`, the place and the stage's drive variables set to the place's drive by `with_drive` over an empty map, with no account.
   - `StartRules { every: Option<String>, given: Given }`: the text, none where no command is named, and what status says (decision 10).
   - `RuleUnread { why: String }`.
   - `Engine::read_rules(&RulesWanted) -> Result<StartRules, RuleUnread>`: `read_rules` of the seam, then `Place::answer` with the command's words. A text of white space alone is unread, for `the command printed nothing`. The folder is the place's location. A standing role's place has several checkouts and is itself no repository, so there it is the folder of its first checkout, which is the place's own repository.
5. **The claim says when it wants the rules.** `StageClaimed` gains `wants_rules: bool` and `rules: Option<Result<(), RuleUnread>>`, and `Claimed` gains `ReadRules`, answered in `decide` after the match on the account and the room and ahead of `ReadOpening`, where `wants_rules` holds and `rules` is none. So a start that is refused or waits anyway runs no command. `wants_rules` is: the stage asks, and the start is fresh or its program builds `Part::Instructions`. A command stage's run (`claim_run`) never wants them.
6. **The command runs under no lock.** `claim` takes one argument more, `rules: Option<&Result<StartRules, RuleUnread>>`, and its error becomes `Unclaimed`: `Not(Start)` or `Rules(Box<RulesWanted>)`. On `ReadRules` it returns the want, having written nothing and let go of the messages that it claimed.
   - `start_stage` leaves the room lock, reads the rules, and claims again as a stage due to start, so the room is judged anew.
   - `start_waiting` reads them between two calls of `claim_waiting`, keeps them for its own run, and claims the stage only where its turn still stands. A stage whose rules another settle reads now is passed over.
7. **Rules that cannot be read make the stage wait for room,** by the branch that a stage with no usable account takes: `no_account || matches!(rules, Some(Err(_)))`. It then holds no start, no room and no account, and keeps its words. Why it waits lives in one memory of flume host, `RulesUnread`, by place and stage: the words, when the read failed, and which stages are read now. `Engine::with_unread_rules` gives every engine that flume host builds the same one, as `with_lease_lapses` does. No event says it: no published schema has one, and after a restart the next settle reads the rules again. Not taken: an event of flume's store, which needs a schema of the cloud's.
8. **Again after 60 seconds.** `start_waiting` passes a stage over until 60 seconds after the read that failed. `RulesUnread::next(now)` gives the time left to the soonest of those moments that is still to come, and none for one that has passed, so a stage short of room makes no loop of settles. `Engine::next_base` answers the lesser of it and what the bases ask for, and flume host's watch already takes that as its next settle. `start_waiting` drops the memory of each stage that no longer waits for room.
9. **The standing prompt and the prompt.** `prompt::LAYERS_APART`, `prompt::standing_prompt`, `start::headed` and the unit test `the_layers_stand_in_their_order` are those of `e791b6e02d`. `Engine::standing_prompt_of(place, stage, rules, settings)` joins the rules and `settings.instructions`. `AgentClaim` carries `standing` to `Agent::command` where the program builds `Part::Instructions`; else `headed` puts it at the head of a fresh prompt. `Engine::fill` takes whether the rules are there, and then puts this constant, `prompt::RULES_AND_SUBAGENTS`, just before the way to stop short:

   > You started with every rule of this repository. A subagent that you start gets none of them: judge against them yourself, or name to it each rule that it must apply.

   It is in the prompt, since the standing prompt holds only what others wrote. A carried start's prompt does not repeat it.
10. **Status says it by the start's settings.** `read_opening` puts one entry more in the start's `from`, `repository_rules`, with `Layer::Repository` and one of these values:
    - `<the command's words>, <n> characters, sha256:<64 hex digits>`, of the text as printed;
    - `none: the default branch names no command, rules.command`;
    - `those that its conversation began with`, for a carried start of a program that takes no standing prompt.

    Status and its person's form show each entry of `from` already, `StageStarted` records the setting's name and source, and the value stays in the start's own file. Not taken: a new field of status that reads the default branch at each ask, which says what a next start would get and not what this one got.
11. **The queue's reason.** `RoomWanted` gains `Rules { why }`, tagged `rules`, given in `Waiting::wants` after a conversation's process and before a pause. Its words are `the rules of its repository, which flume could not read: <why>`, the white space of `why` made single spaces. `Queue::ahead` counts no such stage, and none whose rules are read now. For the cloud's socket (`lacks`, `crates/flume/src/host/socket.rs`) it lacks the host's room, as a stage that waits its turn does, since version 4 names no other. The reason is an added requirement of `host-queue`, not a changed one, because the change on a piece's own rules changes that requirement.
12. **`flume prompt`.** `Answer::Prompt` gains `standing: Option<String>`, left out where none, printed as `e791b6e02d` prints it. For a stage that asks, `Engine::prompt` reads the rules and keeps nothing in `RulesUnread`; unread, it is refused: `the stage <stage> starts with the rules of its repository, which flume could not read: <why>`.
13. **Flume's own kinds.** `repository_rules = true` stands in the `params` of propose and verify of `change@14`, with a comment that names `a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository`. Its hash in `OWN_HASHES` of `crates/flume/tests/profiles/built_in.rs` changes with it.
14. **This repository** gives `[rules] command = ["boom", "rules"]`. Flume reads it at the default branch, so it works from the day that it stands on `main`; until then status says that no command is named. The host's `drive_variables` name `BOOM_DRIVE`, by which `boom` finds the drive's store.

## Where the four pieces meet

Whichever lands second makes these edits as it takes the base in. This change needs none of them to be built.

| Place | With | What the union is |
|---|---|---|
| The files of decision 1 | both | alike byte for byte |
| `RulesRead::Read`, `[rules]`, `FakeKinds` | a piece's own rules | `command` beside `one` |
| `RulesWanted`, `StartRules`, `RuleUnread`, `Unclaimed`, `RulesUnread`, `claim`'s argument | a piece's own rules | one read gives both: `every`, and `work` for the prompt; `RuleUnread` gains `rule: Option<String>`, none meaning all the rules; `wants_rules` holds where either is wanted |
| `RoomWanted` | a piece's own rules | `Rules` beside `Rule` |
| `Engine::standing_prompt_of` | the goals and the intent | goals, rules, intent's words, standing instructions, settings' instructions |
| The requirement on the layers' order in `standing-prompt` | the goals and the intent | the rules named after the goals |
| `Engine::fill` | the goals and the intent, a piece's own rules | the words on subagents, then those on `flume intent`, then the way to stop short |
| `change@14`'s `params` and its hash | all three | each key, and the hash of the whole |

## Risks / Trade-offs

- [The standing prompt grows by about 40,000 tokens here] → it is paid once for each session and then read from the prompt cache; a stage that builds does not ask.
- [Every launch in a place whose command hangs takes 30 seconds longer] → the read holds no lock, one read runs for each stage, and a minute passes before the next.
- [A host with no store of the drive, or an old boom, starts no such stage] → status gives the command's words, which name what is missing.
- [A resume with a changed text reads its conversation anew at its provider, not from the cache] → the decision has each start take the newest rules.
- [A program with no standing prompt gets the rules in its first prompt, which its compaction can drop] → status shows its parts as degraded already; the claim's promise holds for a program that takes a standing prompt.
- [A stage short of room shows the words of a read more than a minute old] → it reads again once room is free, before it starts.
