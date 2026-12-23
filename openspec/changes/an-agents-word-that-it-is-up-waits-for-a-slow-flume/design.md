# Design

## Context

See proposal.md for why. These facts of the code shape the approach:

- **The hook asks before it writes.** `ack_started` in `crates/flume/src/profiles/agent/claude/hook.rs` builds a core for one thing: `Engine::start_record`, which gives the place's own folder and the start's record. Every build first reaches flume host (`run_in` in `commands/mod.rs`), and each wait there may last 60 seconds. `plugins/claude/hooks/hooks.json` gives the hook 20. `ack_received` asks the same.
- **All that follows is local.** The comparison is of digests keyed by `FLUME_SECRET`, which the hook holds, and the ack is a file in `claude/<identity>/` of the place's own folder.
- **flume already reads the word by looking.** `Agent::started` and `started_without` read those files. A place with a live start is always pending (`pending.rs`), so each watch's settle reads them, 60 seconds apart at most by default. Nothing has to tell flume host.
- **A lost received ack is not made up for.** Claude Code's profile reads the transcript only for a slash command. For any other prompt with no ack it reads not received, so the prompt is typed a second time and the start is then read never begun.
- **A command's files are written before the open.** `Engine::open` writes `AgentCommand::files` through the store, readable by the host's user alone, and refuses the start where they cannot be written.
- **`settle_at` waits 60 seconds a line.** The hook calls it after it wrote that the agent began otherwise, and gives its answer to Claude Code only after that.

The claims this design rests on:

- `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`: the word stays the agent's own.
- `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`: the comparison is unchanged, and no value is written.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`: a flume host that is away loses no word.
- `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`: where the record and the word stand.
- `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`.
- `each-command-of-flume-asks-flume-host`: it binds a command that builds its core or reaches the store. A matching ack does neither, and writes no held state. An ack with no record file still builds the core, and so still reaches flume host first.
- `flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`.
- `a-settle-reads-only-the-places-where-something-is-pending`.
- `code-outside-a-profile-names-no-tool`: the core writes the file for each agent whose profile builds started, and names no program.

It departs from none of them. That the word needs no answer from flume host guides each later agent profile too, so it is proposed to Boom as a new version of `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`. This design does not wait on it.

## Goals / Non-Goals

**Goals:**

- No wait on flume host stands between an agent that is up and its word on disk.
- flume host needs no new path to read it.

**Non-Goals:**

- flume's launcher, `flume ack launched`, for a program whose profile does not build started. It asks flume host before it runs the program, whether the start is still live. No agent is up yet, so none is left at an empty prompt: where nobody answers, the launcher runs nothing and its start ends as one that never came up.
- A faster next look. A start goes on within the watch's bound, as it does now after an ack.
- The hooks that need the core for their answer: the stop check, the guard's refresh, `deliver`, `usage` and the status line. The asking mark and the last words keep their path too, as neither says that an agent is up.
- Why flume host answers slowly under load.

## Decisions

### 1. The core writes the start's record as a file of the agent's command

`Engine::open` adds one file to `command.files` where the profile builds started: `record.json` in the start's run folder, `ran/<identity>/` (`command::run_folder`), the `StartRecord` as JSON. It sets `FLUME_RECORD` to its path in `command.env`. `AgentClaim` carries the record out of the claim, so the file is what the held state records. `write_files` then writes it before the open, and refuses the start where it cannot. The identity names the resume too, so each resume has its own file.

`start_record.rs` holds the variable's name, `RECORD_VARIABLE`, the path and the file's reader, so the writer and the reader share one form. The digests stay as they are: `FLUME_RECORD` is not among them, since the file cannot hold a digest of what names it to any use, and a variable of that name in the agent's own settings is left out of them too. Decision 2 says what a wrong path does.

- Not taken: the hook writes its raw facts, and flume compares them at its look. The digests of a whole environment, or its values, would have to be written, and the agent seam would have to take the start's record and secret. The comparison at the hook is unchanged code.
- Not taken: the hook writes its word where flume host does not answer in time, and asks as now where it does. It would be two paths for one word, the second used only under load.
- Not taken: a longer timeout in `hooks.json`. The hook would hold the agent up for longer, and a flume host that is away would still lose the word.
- Not taken: the profile writes the file, as it writes the standing prompt. `Agent::command` is not given the record, and each later profile would write its own.
- Not taken: the hook finds the folder from `FLUME_PLACE` and the state folder. That spells the store's layout a second time in the profile.

### 2. Both acks take the record from one function

`recorded(start, build)` in `hook.rs` gives the place's own folder and the record. With `FLUME_RECORD` set it reads the file, and takes it only where the record's digest of `FLUME_AGENT` equals the digest that this process's `FLUME_AGENT` and `FLUME_SECRET` give. That one check is the secret's and the identity's both, so another secret, or another start's file, is refused before anything is written, as the core refuses it now. The place's own folder is the one that holds `ran/`: the reader takes it from the path, which must end in the agent's own `ran/<identity>/record.json`, so a path of any other form is refused before the file is read.

A file that is gone refuses the ack. So a hook that runs after the tidy never makes the place's folder again. It does not fall back to flume host there: the start is over.

With no `FLUME_RECORD` it asks the core, as now. A plugin's hooks name the binary by path, and an install may put a new binary at that path while an older flume's agents still run.

The file does not say whether the start is still the place's live one, which the core's ask did. Nothing rests on that. Each start's word stands under its own identity, and flume reads the word of a start only through the held state that names it. A start read never begun at its limit whose agent says it is up later is taken up again by the settle's own rule, and one whose open went unanswered is not.

- Not taken: only the started ack reads the file. A start whose agent is up would then stop at its first prompt under the same load.

### 3. The settle a hook asks for is bounded

`began_otherwise` writes `unsettled.json` first, as now, then asks for the settle with 5 seconds in all for the connect, the hello and the answer, by `line.rs`'s `Bounds` with a moment. `served.rs` gains the ask that takes that moment; `settle_at` keeps its 60 seconds for the other callers. The block of a first prompt in another mode so reaches Claude Code within the hook's 20 seconds, and the agent takes no turn in a mode it was not asked to run in.

- Not taken: no ask at all. The settle at once is what ends such an agent and starts its stage afresh without waiting for the watch.

### 4. The tests stop a real flume host

The end-to-end tests stand in `crates/flume/tests/profiles/hooks_claude.rs`, over the built binary, the printed command and a real `flume host`. A SIGSTOP to flume host's process leaves its socket open and answering nothing, which is a silent flume host; `FlumeHost::pid` gives the process. A guard sends SIGCONT on every way out of the test, so its stop still ends clean. The test holds it for 21 seconds, longer than the hook's 20, and serves flume host with a watch's bound of 1 second in place of the suite's `1h`, so only flume host's own look moves the start. `status` is asked only once flume host runs again.

The printed command carries its prompt, so the prompt typed after the word is the engine's scenario over the fakes.

Both test hosts give the hooks an environment built by hand, in `hooks.rs` and `hooks_claude.rs`. Each gains `FLUME_RECORD` as the printed environment file gives it.

## Risks / Trade-offs

- [The agent, as the host's user, can write its own `record.json`] → It can write its own `started.json` today. The record guards against a wrong start, not against the host's user.
- [A test of 21 seconds in the fast layer] → It waits and takes no processor, and runs beside the others.
- [A record file is one more file per start] → It is small, and goes with the place.

## Migration Plan

None is needed. An agent started before has no `FLUME_RECORD` and acks through flume host as before. An older flume ignores the file and the variable.
