# claude-code-plugin Specification

## Purpose
flume's plugin for Claude Code, written by the binary and loaded into
every agent it starts and installable in any session: the hooks that
acknowledge a start and each prompt, mark a question asked, keep an
agent from submitting or landing, and settle the place once its agent is
quiet, and the status tool any session may ask.

## Requirements

### Requirement: The plugin's hooks

flume's Claude Code plugin SHALL hold SessionStart, UserPromptSubmit,
PreToolUse, PostToolUse, Stop and SessionEnd hooks, and StopFailure and
the permission-request or permission-prompt notification hook where the
pinned Claude Code has them, each running `flume hook <event>` by the
binary's absolute path; every hook SHALL exit 0 and never hold up a
start or a turn, and each but SessionStart SHALL do nothing in a session
flume did not start (C.4, section 9; record 0016).

#### Scenario: A session the operator started

- **WHEN** each hook but SessionStart runs with no `FLUME_AGENT` in its environment
- **THEN** each allows what it was asked and writes nothing

### Requirement: The acks and the asking mark

SessionStart SHALL run the started ack and UserPromptSubmit the received
ack, each skipping a subagent's input; the asking mark SHALL cover a
permission prompt and clear at UserPromptSubmit and SessionStart as
well as on the answer; StopFailure SHALL record its reason as the
agent's last words (35, 38, 43, 90; record 0016).

#### Scenario: A question dismissed

- **WHEN** an agent opens `AskUserQuestion`, the question is dismissed with no PostToolUse, and the next prompt is submitted
- **THEN** the UserPromptSubmit hook clears the mark, and asking reads no (90)

#### Scenario: A usage limit ends the turn

- **WHEN** the pinned Claude Code's StopFailure hook runs with a usage limit's reason
- **THEN** the reason is recorded as the agent's last words, which status gives with the agent (43)

### Requirement: The plugin passes validation

The plugin SHALL pass the pinned Claude Code's strict validation.

#### Scenario: The plugin validates

- **WHEN** the pinned Claude Code validates the plugin strictly
- **THEN** it passes

### Requirement: /launch, and launch, status, message and wake over MCP

The plugin SHALL give every session `/launch <brief>`, which launches
through `flume launch --json` and reports the place, and SHALL serve
over MCP by `flume mcp` the tools `status`, answering what `flume status
--json` answers and settling nothing, and `message`, `launch` and
`wake`, each of the last three turned into the command line's arguments
and run by its parser and act, its result the act's JSON and a refusal
marked an error (7, 53, 57, 60, 132, section 9).

#### Scenario: status over MCP

- **WHEN** a scripted MCP session initializes `flume mcp`, lists its tools and calls `status`
- **THEN** the tool's result is the JSON `flume status --json` gives over the same state, and nothing is written

#### Scenario: message over MCP

- **WHEN** a scripted MCP session calls `message` with the target `east/planner` and words, on a host whose source declares the address with a run
- **THEN** the tool's result is the JSON `flume message east/planner <words> --json` gives, its key `message/east/planner/<token>`

#### Scenario: launch over MCP, refused as the command line refuses it

- **WHEN** a scripted MCP session calls `launch` naming a kind no declaration holds
- **THEN** the tool's result is the refusal `flume launch` gives for it, marked an error, and no place is made (4)

### Requirement: Installed from the repository's marketplace

The repository SHALL hold a marketplace listing the plugin, so a
session installs it, and the binary SHALL write the same plugin for the
agents it starts, once per revision of flume and binary, its manifest
naming the binary's revision as the plugin's version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The plugin an agent loads

- **WHEN** the binary gives an agent's command twice
- **THEN** both name one plugin directory, written once, whose files equal `plugins/claude` but for the manifest, which names the binary's revision as its version

### Requirement: SessionStart compares the start's record before it acks

The SessionStart hook SHALL compare its program, read from its parent
process, and the digest of each variable the start's record names, in
its own environment and keyed by `FLUME_SECRET`, with the start's
record before it acks; on any difference it SHALL ack nothing, record
the start's variables that differ by name, start a settle in the
background and exit 0 (35, 121, 161, C.4).

#### Scenario: A variable with another value

- **WHEN** the hook runs for a start whose record names `CLAUDE_CONFIG_DIR` and its environment holds another value
- **THEN** no started ack is written, the agent's record names `CLAUDE_CONFIG_DIR` as different with no value, a settle of the place is started, and the hook exits 0 (161)

#### Scenario: Another program

- **WHEN** the hook's parent runs a program other than the one the start's record names
- **THEN** no started ack is written and the record says the program differed (161)

#### Scenario: A session flume did not start

- **WHEN** the hook runs with no `FLUME_AGENT` in its environment
- **THEN** it compares nothing, acks nothing and records nothing of a start, runs `flume inbox` as "SessionStart gives a caller's session what waits on it" says, and exits 0 (43, C.4)

### Requirement: StopFailure records its error and when it ran

The StopFailure hook SHALL record, beside the agent's last words, the
failure's `error` and the host's time when it ran, so the profile reads
a usage limit and its reset from them (43, 151, C.4).

#### Scenario: A usage limit's failure

- **WHEN** the hook runs with `error` `rate_limit` and a usage limit's words
- **THEN** the agent's record holds the words as its last words, the error and the time the hook ran (43, 151)

### Requirement: UserPromptSubmit compares the mode at the start's first prompt

At the start's first prompt, the first with no received ack where no
word that the agent began otherwise stands, the UserPromptSubmit hook
SHALL compare its input's `permission_mode`, `default` read as
`manual`, with the start's record before it acks received, where the
record names a mode, since 2.1.322 gives a SessionStart input none
(161, 162, C.4).

#### Scenario: SessionStart acks on the program and the variables

- **WHEN** the SessionStart hook runs for a start whose record names `bypassPermissions`, its input naming no mode, as 2.1.322's never does, and its program and variables as the record names them
- **THEN** the started ack is written (35, 161)

#### Scenario: manual read back as default

- **WHEN** the hook runs at the first prompt of a start whose record names `manual`, its input's `permission_mode` reading `default`
- **THEN** the received ack is written and nothing is blocked (161, C.4)

#### Scenario: No mode in the record

- **WHEN** the hook runs at the first prompt of a start whose record names no mode, its input's `permission_mode` reading `acceptEdits`
- **THEN** the received ack is written, no mode compared (161, 162)

### Requirement: A first prompt in another mode is blocked

Where the mode a start's first prompt names is not its record's, or
the input names none, the UserPromptSubmit hook SHALL answer a block
with words naming both modes, so the prompt is held back and the agent
takes no turn, ack nothing, record the mode asked and the mode begun
with the started ack's session, start a settle in the background and
exit 0 (35, 121, 161, 162, S67).

#### Scenario: Another mode

- **WHEN** the hook runs at the first prompt of a start whose record names `bypassPermissions`, its input's `permission_mode` reading `default`
- **THEN** it answers a block naming `manual` begun where `bypassPermissions` was asked, no received ack is written, the agent's record names the mode asked `bypassPermissions` and the mode begun `manual`, a settle is started, and the hook exits 0 (161, 162, S67)

#### Scenario: No mode in the input

- **WHEN** the hook runs at the first prompt of a start whose record names `acceptEdits` and its input carries no `permission_mode`
- **THEN** the prompt is blocked, no received ack is written, and the agent's record names the mode asked `acceptEdits` and no mode begun (161)

### Requirement: A later prompt or SessionStart of a started session compares no mode

A prompt after the start's first, a message among them, and a
SessionStart after its session resumed, cleared or compacted, SHALL
compare no mode, and SHALL ack where everything else matches, a
SessionStart recording the session's transcript, since the mode is read
at the agent's start and a started session's mode is its own (161,
162).

#### Scenario: A later prompt and a compaction after the mode moved

- **WHEN** a start's first prompt was taken in `acceptEdits`, a later prompt's input reads `default`, and the session compacts
- **THEN** the later prompt is acked received, the started ack is written again with the session's transcript, and nothing is recorded as unsettled (161, 162)

### Requirement: flume ack received takes the mode the session runs in

`flume ack received` SHALL take `--mode <value>`, the mode the session
runs in as the program names it, and compare it at the start's first
prompt as the hook compares its input's `permission_mode`; `flume ack
started` SHALL compare no mode (135, 161).

#### Scenario: An ack by hand with no mode

- **WHEN** `flume ack received` runs at the first prompt of a start whose record names `acceptEdits`, once with `--mode acceptEdits` and once with no `--mode`
- **THEN** the first is taken, and the second acks nothing, naming the mode asked and no mode begun (135, 161)

### Requirement: SessionStart compares the session a start resumes

Where the start's record names the session it resumes, the SessionStart
hook SHALL compare its input's `session_id` with it before it acks; on
a difference it SHALL ack nothing, record that the agent came up in
another session, naming none, start a settle in the background and exit
0 (35, 121, 161, 179, C.4).

#### Scenario: A carried start in another session

- **WHEN** the hook runs for a start whose record names the session `s-1`, its input naming `s-2`
- **THEN** no started ack is written, the agent's record says it came up in another session and names neither, a settle of the place is started, and the hook exits 0 (161, 179)

#### Scenario: A start that resumes nothing

- **WHEN** the hook runs for a start whose record names no session
- **THEN** it compares no session, and acks on the program and the variables as before (161)

### Requirement: The started ack records the transcript's length once

The started ack SHALL record the length of the session's transcript
when the start's first ack came, none written reading as 0, and a later
SessionStart of the start, a compaction's or a clear's, SHALL keep the
length the first recorded (91, 179, C.4).

#### Scenario: A carried start's length

- **WHEN** the hook acks a carried start whose transcript holds 4,096 bytes
- **THEN** the ack records 4,096 (179)

#### Scenario: A compaction after the ack

- **WHEN** a start acked at a length of 4,096 compacts, and SessionStart runs again with `source` `compact`
- **THEN** the ack still records 4,096 (91, 179)

### Requirement: The plugin pins the place's line under the prompt

In a session flume started, its environment naming `FLUME_PLACE` and `FLUME_AGENT`, flume's Claude Code plugin SHALL pin the line `flume hook status-line` prints as the plugin's own status line with `$.ui.status`, from a hooks module, at the session's start, after each tool call, at each turn's end and every ten seconds while the session lives, removing it where the hook prints nothing; outside such a session it SHALL pin nothing and run nothing (56, 60, 72, C.4; core.13).

#### Scenario: A code agent's session

- **WHEN** the module runs at `session.start` under the pinned engine's `plugin test`, the session's environment naming a place and an agent, and the hook prints `fix--one · fix@1 · code · run 1 · working`
- **THEN** the plugin's pinned status line is `fix--one · fix@1 · code · run 1 · working`

#### Scenario: Redrawn while the session is idle

- **WHEN** ten seconds pass after the session's start and the hook then prints `fix--one · fix@1 · code · run 1 · held`
- **THEN** the pinned status line is `fix--one · fix@1 · code · run 1 · held`, with no tool call or turn between

#### Scenario: A place the core no longer reads

- **WHEN** the hook prints nothing at a tick
- **THEN** the plugin's pinned status line is removed

#### Scenario: Outside a session flume started

- **WHEN** the module runs at `session.start` in a session whose environment names no `FLUME_PLACE`
- **THEN** it pins nothing, runs no process and registers no clock

### Requirement: hook status-line prints the place's line

In a session flume started, `flume hook status-line` SHALL print, on one line, the line of the place `FLUME_PLACE` names, asked alone with the identity `FLUME_AGENT` names, as the core gives it, and SHALL exit 0, printing nothing where the core cannot read the place or outside a session flume started (56, 57, 60; core.14).

#### Scenario: A code agent's line

- **WHEN** the hook runs in the environment of a fix place's code agent flume launched under the printed command
- **THEN** it prints `fix--one · fix@1 · code · run 1 · starting`, the same as `flume status fix--one --line`, and exits 0 (S14)

#### Scenario: Outside a session flume started

- **WHEN** the hook runs with no `FLUME_PLACE` and no `FLUME_AGENT`
- **THEN** it prints nothing, runs nothing, and exits 0

### Requirement: The status line writes nothing

`flume hook status-line` SHALL write nothing under flume's state, the place or the account's configuration, settle nothing and start no agent (57; core.16).

#### Scenario: Every file unchanged

- **WHEN** the hook runs ten times in a code agent's environment
- **THEN** every file under the scratch state directory has the digest it had before, and the place's held state is at the same version (57)

### Requirement: The engine the module rests on pinned to the release the tree holds

The plugin SHALL keep the engine types the pinned Claude Code writes, a
`check-fast` task SHALL fail where they differ from the pinned
release's, and its modules and tests SHALL be typed against them, so
`$.ui.status`, `$.clock.every`, `$.process.run` with its `stdin`,
`$.env.get`, `$.prompt.submit` with its `asUser`, `session.measure`
with its `changed` and `rateLimits`, and the other events the modules
register on are the pinned release's (C.4; core.22, core.39).

#### Scenario: A release that moves the engine

- **WHEN** the vendored engine types differ from those the pinned Claude Code writes
- **THEN** `plugin-claude:engine-types` fails naming the file and the release (core.22)

### Requirement: SessionStart gives a caller's session what waits on it

In a session flume did not start, SessionStart SHALL run `flume inbox`
as the session the terminal names, never as a role's address,
confirming on receipt each end it is handed, and SHALL give the agent,
as added context, each end and each waiting place it answers with the
key, whether its agent is kept open and until when, and how to answer,
hold or leave it; or nothing where it answers nothing, no session is
named, or flume does not answer (43, C.4; weir 103).

#### Scenario: A restarted pane

- **WHEN** a session flume did not start begins in the pane `ops`, a place whose recipient is `ops` waits on a retry of construct with a stop-short handed over before, and SessionStart runs
- **THEN** the hook's output gives the agent the place, the stop-short's words, its key and the three ways on, the stop-short reads handed to `ops` by `session_start` and confirmed by it, and the hook exits 0 (S94)

#### Scenario: Nothing waits

- **WHEN** the same hook runs for a session nothing is pending for and nothing waits on
- **THEN** it gives no output and exits 0

#### Scenario: An address in the environment

- **WHEN** SessionStart runs in a session flume did not start with `FLUME_RECIPIENT=east/planner`, and an end stands pending for `east/planner`
- **THEN** the hook collects as the session the terminal names, and the end stays pending for `east/planner`, handed to it by nothing

#### Scenario: flume unreachable

- **WHEN** the configuration cannot be read and SessionStart runs in a session flume did not start
- **THEN** the hook gives no output and exits 0

### Requirement: The MCP tools take the command line's words

`flume mcp`'s `message` SHALL take `target`, `words`, `within` and
`answers`; its `launch`, `kind`, `name`, `brief` and the command's other
words and switches by their long names, `base`, `recipient`, `hold`,
`hold_submission`, `mark`, `priority`, `stall_after`, `agent`, `stream`
and `intent`, arrays where the flag repeats; its `wake`, `address`; its
`hibernate`, `place` and `force`; its `resume`, `place`; and `status`
alone SHALL be read-only (7, 53, 60, 132, 212, 213).

#### Scenario: The tools listed

- **WHEN** a scripted MCP session lists `flume mcp`'s tools
- **THEN** it lists `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, each with its input schema, `status` alone read-only

### Requirement: The deliver mod runs the hook at the session's wait

In a session whose environment names `FLUME_PLACE`, `FLUME_AGENT` and
`FLUME_DELIVER`, flume's plugin SHALL run `flume hook deliver` from its
hooks module, `hooks/flume.ts`, at the session's start and at each
turn's end, each after the engine's own, and every ten seconds while no
turn runs, one run at a time, each bounded at ten seconds; outside such
a session it SHALL register no clock and run nothing (54, 214, 215,
C.4; core.13).

#### Scenario: Words at a turn's end

- **WHEN** the module runs over a host whose `flume hook deliver` prints a batch, in a session naming the three variables, and a turn completes
- **THEN** it runs `flume hook deliver` once after the turn and submits the batch once, as the user's words, and the prompt box is not written

### Requirement: The deliver mod submits what the hook prints

The module SHALL submit what a run that exits 0 prints by
`$.prompt.submit` with `asUser`, leaving the prompt box as it stands,
and SHALL submit nothing for a run that fails or prints nothing (54,
215, C.4).

#### Scenario: Nothing to deliver

- **WHEN** the hook prints nothing, or exits 1, at a turn's end
- **THEN** nothing is submitted

#### Scenario: Idle ticks

- **WHEN** the session is idle and the module's clock moves thirty seconds, then a turn starts and the clock moves thirty seconds more
- **THEN** the hook runs three times while idle and none while the turn runs

#### Scenario: A session without the variable

- **WHEN** the module runs in a session naming `FLUME_PLACE` and `FLUME_AGENT` but no `FLUME_DELIVER`, and in one flume did not start
- **THEN** it registers no clock and runs nothing in either

### Requirement: The plugin carries its one hooks module

`hooks/hooks.json` SHALL name `./flume.ts` as its one module, which
pins the place's line and holds the deliver part, since the pinned
Claude Code takes one hooks module per plugin, each event's hook once
in it and `$` into no function of another file; and the binary SHALL
write it into the plugin it gives each agent, naming the binary by its
absolute path, the plugin passing the pinned Claude Code's strict
validation (C.4).

#### Scenario: The plugin written for an agent

- **WHEN** the binary writes the plugin for a start
- **THEN** its `hooks/flume.ts` names the binary's absolute path where `plugins/claude` names `flume`, it holds no `hooks/line.ts`, and `claude plugin validate --strict` passes over it

### Requirement: hibernate and resume over MCP

`flume mcp` SHALL serve `hibernate` and `resume`, each turned into the
command line's arguments and run by its parser and act, its result the
act's JSON and a refusal marked an error (60, 212, 213, C.2).

#### Scenario: A hibernate refused as the command line refuses it

- **WHEN** a scripted MCP session calls `hibernate` naming a fix's place
- **THEN** the tool's result is the refusal `flume hibernate` gives, naming the place, marked an error

#### Scenario: A resume of nothing hibernating

- **WHEN** a scripted MCP session calls `resume` naming a place whose stage does not hibernate
- **THEN** the tool's result is the refusal `flume resume` gives, marked an error, and nothing is started

### Requirement: The plugin passes each report of the windows to hook usage

In a session whose environment names `FLUME_PLACE` and `FLUME_AGENT`,
a hooks module of flume's plugin SHALL, at each `session.measure` whose
`changed` names `rateLimits` and whose `rateLimits` holds a window, run
`flume hook usage` with `{"rateLimits": …}` on its standard input,
waiting on no run; at any other measure, and in any other session, it
SHALL run nothing (184, 211, C.4; core.13).

#### Scenario: A report passed

- **WHEN** the module runs at `session.measure` under the pinned engine's `plugin test`, the session's environment naming a place and an agent, `changed` naming `context` and `rateLimits`, and `rateLimits` giving `five_hour` 42 resetting at `2026-11-05T17:00:00.000Z` and `seven_day` 18
- **THEN** it runs `flume hook usage` once, its standard input `{"rateLimits": …}` holding those two windows as given (211, C.4)

#### Scenario: A measure of the context alone

- **WHEN** `changed` names `context` alone
- **THEN** the module runs nothing (C.4)

#### Scenario: No window to pass

- **WHEN** `changed` names `rateLimits` and `rateLimits` is empty
- **THEN** the module runs nothing (184)

#### Scenario: A run that fails

- **WHEN** the hook exits 1 at one measure, and cannot be found at the next
- **THEN** the module throws nothing into the engine, and runs the hook again at the measure after (C.4)

#### Scenario: Outside a session flume started

- **WHEN** the module runs at `session.measure` in a session whose environment names no `FLUME_PLACE`, or no `FLUME_AGENT`
- **THEN** it runs no process (C.4)

### Requirement: hook usage keeps the windows and has the core take them

In a session flume started, `flume hook usage` SHALL keep the windows
on its input beside the start's record with the time it ran, a later
report kept there standing, and ask the core to take the start's
reading with `FLUME_AGENT` and `FLUME_SECRET`; a report with a window
in no form the profile reads SHALL keep nothing. It SHALL print nothing
and exit 0, and in any other session read and write nothing (184, 211,
C.4).

#### Scenario: A report under an account

- **WHEN** a fix's code agent flume launched under work-1 with the printed command runs the hook with `five_hour` 42 resetting at 17:00 and `seven_day` 107.5
- **THEN** `accounts/work/work-1.json` holds a reading taken at the hook's time from the code agent's identity and the session its started ack names, `five_hour` 42 resetting at 17:00 and `seven_day` 100, `flume status --json` gives it fresh, and the hook printed nothing and exited 0 (184, 185, 211)

#### Scenario: A window in no such form

- **WHEN** the hook runs with a window naming no `kind`, then one whose `percentUsed` is `"42%"`, then one whose `resetsAt` is `at five`
- **THEN** each keeps nothing, the account's reading stands as it was, and the hook exits 0 each time (184)

#### Scenario: A start under no account

- **WHEN** a code agent flume launched on a host with no pool runs the hook with one window
- **THEN** the report is kept beside its start's record, no account's document is written, and the hook exits 0 (184)

#### Scenario: Outside a session flume started

- **WHEN** the hook runs with no `FLUME_AGENT` and no `FLUME_SECRET`
- **THEN** it prints nothing, every file under the scratch state directory has the digest it had before, and it exits 0 (C.4)

### Requirement: A role's session takes its deliveries through the deliver part, its draft kept

Under herdr, a standing role's session whose agent's profile offers
deliver SHALL take each message for its address through the plugin's
deliver part, `flume hook deliver` run while the session waits, as its
next prompt, nothing typed into its pane by flume, each message
recorded handed to the address by `message`; and words typed into its
input and not submitted SHALL stay there, the person's to submit (54,
193, 214, 215, C.4).

#### Scenario: A message while words are half typed

- **WHEN** under the pinned herdr and the stand-in, whose session runs the deliver part as the pinned release runs the plugin's module, the standing role `w/ops` of a scratch source is woken, its talk takes its first prompt and waits, words are typed into its pane and not submitted, and `flume message w/ops` gives it a message
- **THEN** the talk's next prompt holds the message with its confirm and not the words typed, the stand-in logs that the plugin's module submitted it and that its input still holds the words, status gives the message handed to `w/ops` by `message` alone, and the enter typed after it submits the words as typed (54, 214, 215)

### Requirement: The setting-up-flume skill

The plugin SHALL carry the skill `setting-up-flume`, which reads
`flume status --binding`, writes the `[profiles]` table of
`.config/flume.toml`, and hands the merge queue's own setup to sluice's
skill `setting-up-sluice`. The binary SHALL write the skill into the
plugin of the agents that it starts. The MCP tool `status` SHALL take
`binding`, which asks for the binding of the repository that the server
runs in.

#### Scenario: The plugin validates with the skill

- **WHEN** the pinned Claude Code validates the plugin strictly
- **THEN** it passes, and the plugin that the binary writes holds each file of `plugins/claude`, the skill among them

### Requirement: An older MCP server refuses each call

At each tool call, `flume mcp` SHALL read the host's version from flume
host's hello. Where the host's names a version and its own names none or
an older one, by SemVer precedence with a prerelease below its release,
it SHALL refuse the call, marked an error, naming both, its own as no
version with its revision, and saying to reconnect the server or start a
new session, and SHALL read and write nothing of the host's state
(an-older-flume-mcp-server-refuses-each-call).

#### Scenario: Each tool called while flume host is newer

- **WHEN** a server of version 0.47.0 is called with each of `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, while flume host's hello names 0.48.0
- **THEN** each call's result is a refusal marked an error that names 0.47.0 and 0.48.0 and says to reconnect the server or start a new session, and the server builds no core and asks flume host nothing past its hello

#### Scenario: A prerelease of the host's version

- **WHEN** a server of version 0.48.0-pre.2 is called with `status` while flume host's hello names 0.48.0, and a server of 0.48.0-pre.1 while it names 0.48.0-pre.2
- **THEN** each call's result is a refusal marked an error that names both versions, and the server builds no core (`an_older_server_refuses_each_call` in `crates/flume/src/commands/mcp.rs`)

#### Scenario: A server of no version while flume host names a release

- **WHEN** a server of no version is called with `status` while flume host's hello names 0.48.0, and while it names 0.0.0
- **THEN** each call's result is a refusal marked an error that says the server is a flume of no version, names its revision and the host's version, and says to reconnect the server or start a new session, and the server builds no core

#### Scenario: The session's start and the tools listed while older

- **WHEN** a server of version 0.47.0, while flume host's hello names 0.48.0, is sent `initialize`, `ping` and `tools/list`
- **THEN** each answers as it does where the versions are the same, the tools listed with their input schemas

### Requirement: An MCP server not older answers as before

`flume mcp` SHALL answer a tool call as it does without the host's
version where its own version and the host's are the same, where its
own is the newer by SemVer precedence, where the host's names no
version (an empty version, or text that is no SemVer version with no
build metadata) whatever its own names, and where no flume host answers
its hello.

#### Scenario: The host's release

- **WHEN** a scripted MCP session calls `status` on a host whose flume host runs the server's own version
- **THEN** the tool's result is the JSON `flume status --json` gives over the same state, and nothing is written

#### Scenario: A newer server, a release of none, and no flume host

- **WHEN** a server of 0.48.0 is called while flume host's hello names 0.47.0 and while it names 0.48.0-pre.2, a server of 0.47.0 while it names an empty version, 0.0.0, `dev` or `0.47.0+build.1`, a server of no version while it names an empty version, and a server of 0.47.0 while no flume host answers
- **THEN** none of the calls is refused for its version, and each goes on to the tool's own answer (`a_server_not_older_goes_on_to_the_tool` in `crates/flume/src/commands/mcp.rs`)

### Requirement: No file of the plugin tells an agent to call a remote

No file that the binary writes into the plugin, the `setting-up-flume` skill among them, SHALL name `git fetch`, `git pull`, `git ls-remote` or `git remote update`. Where the skill reads `origin` as the host's copy last fetched it, it SHALL tell the agent to run the merge queue's refresh, `sluice refresh`, to bring the copy up (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: The plugin's files read

- **WHEN** the unit test `no_file_of_the_plugin_tells_an_agent_to_call_a_remote` reads each file that the binary writes into the plugin
- **THEN** none names `git fetch`, `git pull`, `git ls-remote` or `git remote update`, and the skill names `sluice refresh`

### Requirement: StopFailure asks flume host to settle the place

Once it has recorded the failure, the StopFailure hook SHALL ask flume
host to settle the place, as the Stop hook does, without waiting on its
quiet, so a stage whose agent stopped at its usage limit moves with no
caller's act (146;
`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: A usage limit settles the place

- **WHEN** the hook runs with `error` `rate_limit` and a usage limit's words in an agent whose start names flume host's socket
- **THEN** flume host is asked to settle the agent's place, and the hook exits 0 whether or not it takes the ask (146)

### Requirement: The received ack clears a failed turn

The record SHALL hold the failure of the agent's latest turn alone: the
UserPromptSubmit hook's received ack SHALL clear the failure that the
StopFailure hook recorded, leaving the agent's last words (146, 151).

#### Scenario: The next prompt clears it

- **WHEN** the StopFailure hook recorded a usage limit, and the agent then takes a prompt that the UserPromptSubmit hook acks received
- **THEN** the agent's record holds no failure, its last words stay, and `spent` reads no (146, 151)

### Requirement: The acks need no answer from flume host

Where `FLUME_RECORD` names a start's record, the SessionStart and UserPromptSubmit hooks, `flume ack started` and `flume ack received` SHALL compare the agent with that file and write their ack in the place's own folder. They SHALL ask flume host nothing where the agent matches. So an ack is written also where flume host is slow or away (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: flume host is silent

- **WHEN** flume host is stopped in its tracks, its socket open and answering nothing, and the SessionStart hook and then the UserPromptSubmit hook run for a start whose agent matches its record
- **THEN** each exits 0 within the 20 seconds Claude Code gives it, says nothing on its error stream, and the start's started ack and received ack stand while flume host is still silent

#### Scenario: No flume host

- **WHEN** no flume host answers on the socket, and the SessionStart hook runs for a start whose agent matches its record
- **THEN** it exits 0, says nothing on its error stream, and the started ack stands

### Requirement: An ack is taken only from the start its record names

An ack that reads the start's record from `FLUME_RECORD` SHALL be refused, writing nothing, where the record's digest of `FLUME_AGENT` is not the one the agent's `FLUME_AGENT` and `FLUME_SECRET` give, or where the file is not there or cannot be read (`each-agent-carries-an-identity-that-no-other-live-agent-carries`).

#### Scenario: Another secret

- **WHEN** the SessionStart hook runs with the start's `FLUME_AGENT` and `FLUME_RECORD` and another `FLUME_SECRET`
- **THEN** no ack and no word that the agent began otherwise is written

#### Scenario: Another start's record

- **WHEN** the SessionStart hook runs with a start's `FLUME_AGENT` and `FLUME_SECRET`, and a `FLUME_RECORD` that names another start's file
- **THEN** nothing is written for either start

#### Scenario: A place tidied away

- **WHEN** the SessionStart hook runs for a start whose place's own folder is gone
- **THEN** it exits 0 and does not make the folder again

### Requirement: An agent with no record file acks through flume host

Where the environment names a start and no `FLUME_RECORD`, as that of an agent an earlier flume started does, each ack SHALL take the start's record from flume's core, which reaches flume host first (`each-command-of-flume-asks-flume-host`).

#### Scenario: An agent of an earlier flume

- **WHEN** the SessionStart and UserPromptSubmit hooks run for a start with no `FLUME_RECORD` in their environment, and flume host answers
- **THEN** both acks are taken as they were

### Requirement: A hook's ask to settle an agent begun otherwise is bounded

Where an ack finds that its agent began otherwise than its start's record, the hook SHALL write what differed before it asks flume host to settle the place, and SHALL wait at most 5 seconds in all for that ask. A settle not taken SHALL lose nothing, since flume reads what was written at its next look (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: Another mode while flume host is silent

- **WHEN** flume host answers nothing, and the UserPromptSubmit hook runs at the first prompt of a start whose record names `bypassPermissions`, its input's `permission_mode` reading `default`
- **THEN** within 20 seconds the hook answers a block naming both modes, no received ack is written, and the agent's record names the mode asked and the mode begun
