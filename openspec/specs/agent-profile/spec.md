# agent-profile Specification

## Purpose
The agent seam, Part B.4, through Claude Code: the command that starts
the pinned program with flume's plugin and the start's variables, its
folder-trust question and answer, and the readings of a start (started,
received, asking, ended, last words) from the plugin's acknowledgements
and the program's transcript.

## Requirements

### Requirement: An agent started as Claude Code with flume's plugin

The agent profile SHALL start an agent as `claude` in the place, with
the plugin of the flume that started it loaded by `--plugin-dir`, the
settings' model, its standing prompt, an environment of the host user's
login environment with its account's variables over it, and
`FLUME_AGENT`, `FLUME_SECRET`, `FLUME_PLACE` and `FLUME_STAGE`, the
identity naming the repository by an id from its common git directory;
and the prompt as its argument under the printed command (29, 32, 33,
88, 144, C.4).

#### Scenario: The command for a code stage

- **WHEN** the profile gives the command for a stage with a model and a standing prompt of many lines under an account giving `CLAUDE_CONFIG_DIR`
- **THEN** it runs `claude` with `--plugin-dir`, `--model` and `--append-system-prompt-file`, naming a file of the start's own beside its record that holds the standing prompt as given, newlines and all, so no argument holds a newline, the account's `CLAUDE_CONFIG_DIR`, the four `FLUME_*` words, and nothing of the caller's session

### Requirement: Readings from the agent's own record

The profile SHALL read own-work and asking from the transcript of the
session the plugin's SessionStart hook recorded for that start in the
place's own folder and the plugin's marks; and last words from the
transcript's last message or the reason the StopFailure hook recorded;
an answer the record does not give SHALL be unknown (43, 77, 90, 91,
93). It SHALL read nothing of whether the session ended, which is the
watch of the agent's terminal.

#### Scenario: Seam scenarios over fixture transcripts

- **WHEN** the agent seam's scenarios run against the profile over fixture transcripts of the pinned Claude Code
- **THEN** each passes: a prompt received by its ack, a background shell started and not finished as own work, an open question as asking, and a missing transcript as unknown

### Requirement: Started and received from the plugin's acks

The profile SHALL read started from the start's started ack, carrying
its identity, secret, the plugin's version and the session, and
received from the start's received ack, carrying the submitted prompt's
digest; only where no ack can come SHALL it read received from the
transcript's user turn or queued `enqueue` record (38, 77, 89, 135;
record 0016). The plugin's version SHALL be the revision of the binary
that wrote the plugin.

#### Scenario: A bare resume

- **WHEN** herdr resumes a start's session with a bare `claude --resume`, no `FLUME_*` in its environment and no `--plugin-dir`
- **THEN** no started ack comes for the start, and `started` reads no (77, S41)

#### Scenario: A prompt queued while the agent worked

- **WHEN** a prompt is typed while the agent works and Claude Code submits it after the turn
- **THEN** the received ack comes at the submission, and `received` reads yes then and not before (38, 89)

#### Scenario: A plugin of another version

- **WHEN** the started ack names a plugin version other than the binary's revision
- **THEN** status reports the difference with the agent, naming the plugin's revision and the binary's

### Requirement: The stop check, the guard and on-quiet through hooks

The profile SHALL offer send-back, the guard and on-quiet through hooks
(108, 110, 112, 115, 116, 121, C.4). The Stop hook SHALL block a stop
with the core's stop-check words. When it lets the agent stop, it SHALL
ask `flume host` to settle the place, and it SHALL start no process
(nothing-detached). The PreToolUse hook SHALL refuse a shell command
that submits, merges or pushes the place's branch, and record the
refusal. It SHALL never refuse `git merge` into the place's branch.

#### Scenario: An agent that would stop with nothing made

- **WHEN** the Stop hook runs for a code stage's agent with no commit since its start
- **THEN** it blocks the stop with words naming commits and `flume needs` (S24)

#### Scenario: An agent tries to push

- **WHEN** the PreToolUse hook gets `git add -A && git push origin HEAD`
- **THEN** it refuses the command, and status lists the refused act (S25)

#### Scenario: An agent merges the base for a conflict

- **WHEN** the hooks test `an_agent_merges_the_base_for_a_conflict` runs the PreToolUse hook for a fix's agent with `git merge 4f2a9c1`, the revision the merge queue tested against, which the host's clone holds
- **THEN** it allows the command and records no refusal (112)

#### Scenario: A conversation's agent stops

- **WHEN** the Stop hook runs for a conversation's agent
- **THEN** it lets it stop and blocks nothing (109)

#### Scenario: The stop's settle is flume host's

- **WHEN** the Stop hook lets a code stage's agent stop with its deliverable made, and `flume host` runs
- **THEN** no process that the hook started runs when the hook ends, and flume host settles the place: the next stage starts

#### Scenario: No flume host answers

- **WHEN** the Stop hook lets an agent stop, and nothing answers on flume host's socket
- **THEN** the hook lets the stop through, starts no process and settles nothing

### Requirement: A wrapped Claude Code starts as the program it wraps

The Claude Code agent profile SHALL name as the program the one a nix
wrapper the settings name execs, with the variables the wrapper sets,
so that herdr detects the agent and flume's foreground check takes the
program that runs (32; record 0018; C.5).

#### Scenario: A wrapper exec'ing its program

- **WHEN** the settings name a wrapper `bin/claude` that execs `bin/.claude` with variables of its own
- **THEN** the start runs `bin/.claude` under the name `claude` with those variables, herdr reads it as Claude Code, and the start is taken

### Requirement: A prompt submitted inside paste tags is received as sent

The Claude Code agent profile SHALL compare a submitted prompt, its
paste tags taken off, with the prompt sent as Claude Code delivers it,
the pinned release's escape of a prompt's text applied, both with their
whitespace collapsed, in the received ack and the transcript alike. It
SHALL NOT undo the escape in the received text, and SHALL forgive
nothing else
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt submitted inside paste tags

- **WHEN** a terminal pastes the prompt and Claude Code submits it inside `<pasted_content id="fad0">` and `</pasted_content id="fad0">`, newlines around them
- **THEN** the received ack carries the digest of the prompt as sent, `received` reads yes, and the stage begins

#### Scenario: Text that only looks like a paste tag

- **WHEN** a prompt quotes `<pasted_content id="ab12">` and `</pasted_content id="ab12">` as text, and the herdr terminal sends it to a Claude Code agent
- **THEN** the agent receives them as `<\pasted_content id="ab12">` and `<\/pasted_content id="ab12">`, inside Claude Code's paste tags where it pasted the prompt, the received ack carries the digest of the prompt with that escape applied, `received` reads yes at the first sending, and the stage begins with no second sending

#### Scenario: Each form the release escapes

- **WHEN** a prompt holds `<PASTED_CONTENT>`, `<Pasted_Content id="FAD0">`, `<pasted-content>`, `< pasted_content`, `<//pasted_content`, `＜pasted_content`, `‹pasted_content` or `<pаsted_content`, its `а` Cyrillic
- **THEN** flume reads each as the pinned release delivered it on 2026-12-08: `<\` in place of the open bracket, the rest as written

#### Scenario: A form the release leaves

- **WHEN** a prompt holds `<\pasted_content`, `<\/pasted_content`, `<pasted_contents`, `<pasted__content` or `<a pasted_content`
- **THEN** flume reads it as written, as the release delivers it

#### Scenario: A prompt that differs

- **WHEN** the agent received `see <\pasted_content id="ab12"> here` and the prompt sent quotes `<pasted_content id="ab13">`, or holds `pasted_content` with no open bracket
- **THEN** `received` reads no

#### Scenario: The escape held to the pinned release

- **WHEN** the tools layer runs the pinned release's own code that builds the pattern for its paste tag, under the devenv shell's Bun
- **THEN** the pattern's shape is the one flume's escape follows, each of its character classes matches the code points flume's does, and the release holds the escape's source fragments byte for byte

### Requirement: The latest turn read from Claude Code's own record

The Claude Code profile's `turn` SHALL read broken off where the StopFailure hook recorded the latest turn's failure, or where the last message is an API error's. It SHALL read ended where the start's own part of the transcript ends with a message that stopped for no tool, and under way where it ends otherwise. What `/exit` and a local command write SHALL count for no turn. It SHALL read unknown where the record or the transcript cannot be read.

#### Scenario: A turn ended, broken off and under way

- **WHEN** the transcript ends in turn with a message that stopped by itself, a prompt, a tool's call, a tool's result and an API error's message
- **THEN** `turn` reads ended, under way three times, and broken off

### Requirement: A usage limit read from Claude Code's own words

The Claude Code profile's `spent` SHALL read yes only where the
StopFailure hook recorded `rate_limit` with words that open as the
pinned release's usage-limit messages do, with the reset that their
`resets <when> (<zone>)` part names, read in that zone from when the
hook ran, `when` a time, or a date and a time joined by ` at ` or `, `.
Such words naming no reset so SHALL read yes with none; a `rate_limit`
with other words SHALL read no (146, 151, C.4).

#### Scenario: A session limit with a time of day

- **WHEN** the hook ran at 13:10 in New York and recorded `rate_limit` with "You've hit your session limit · resets 3pm (America/New_York)"
- **THEN** `spent` reads yes until 15:00 that day in New York (151, C.4)

#### Scenario: A weekly limit with a date

- **WHEN** the hook ran on 2026-11-05 at 20:40 UTC and recorded `rate_limit` with "You've hit your weekly limit · resets Nov 8 at 12am (America/New_York)"
- **THEN** `spent` reads yes until 2026-11-08 at 05:00 UTC (151, C.4)

#### Scenario: A weekly limit with a date joined by a comma

- **WHEN** the hook ran on 2026-12-18 at 00:14 UTC and recorded `rate_limit` with "You've hit your weekly limit · resets Dec 22, 7am (America/New_York)"
- **THEN** `spent` reads yes until 2026-12-22 at 12:00 UTC (151, C.4)

#### Scenario: A date in another year joined by a comma

- **WHEN** the hook ran on 2026-12-30 at 18:00 in London and the words say "resets Jan 3, 2027, 9am (Europe/London) · progress saved"
- **THEN** `spent` reads yes until 2027-01-03 at 09:00 in London (151)

#### Scenario: A reset past midnight

- **WHEN** the hook ran at 23:40 in UTC and the words say "resets 1am (UTC)"
- **THEN** `spent` reads yes until 01:00 UTC the next day (151)

#### Scenario: A budget with its plan limit's reset

- **WHEN** the words are "You've hit your team's shared budget · raise it at https://claude.ai/admin-settings/usage · your weekly limit resets Nov 8 at 12am (America/New_York)"
- **THEN** `spent` reads yes until 2026-11-08 at 05:00 UTC (151, C.4)

#### Scenario: No reset in the words

- **WHEN** the words are "You've hit your limit"
- **THEN** `spent` reads yes with no reset (146, 151)

#### Scenario: A reset in a form the release does not write

- **WHEN** the words are "You've hit your weekly limit · resets Monday (UTC) · progress saved"
- **THEN** `spent` reads yes with no reset (146, 151, C.4)

#### Scenario: A model under high load

- **WHEN** the hook recorded `rate_limit` with "Opus is experiencing high load, please use /model to switch to Sonnet"
- **THEN** `spent` reads no, and the words stay the agent's last words (43, 151)

### Requirement: The credentials Claude Code keeps from its hooks

The Claude Code profile's `withheld` SHALL name the credential
variables the pinned release keeps from every process it starts, its
hooks among them: its own list of credentials, the file-descriptor ones
it spreads into that list, and the memory service's token (161, C.4).

#### Scenario: The account's token

- **WHEN** a start's account gives `CLAUDE_CONFIG_DIR` and `CLAUDE_CODE_OAUTH_TOKEN`
- **THEN** `withheld` names `CLAUDE_CODE_OAUTH_TOKEN` and not `CLAUDE_CONFIG_DIR`, the start's record names `CLAUDE_CONFIG_DIR` alone of the two, and the SessionStart hook, whose environment holds no token, acks (161)

### Requirement: Own work read before the first turn

The Claude Code profile's `own_work` SHALL read no for a session whose
transcript the release has not yet written, since it writes the
transcript at the session's first message and own work starts only in a
turn; a transcript that cannot be read SHALL read unknown (91, 93).

#### Scenario: Idle at its prompt

- **WHEN** an agent's SessionStart hook recorded its session and transcript, and the agent sits at its prompt with no turn taken and no transcript written
- **THEN** `own_work` reads no and `asking` reads no (31, 90, 91)

### Requirement: The words pinned to the release the tree holds

A `check-tools` test SHALL read the pinned Claude Code and require the
source of its usage-limit words to stand byte for byte as the profile
reads them: its list of usage-limit openings, the `You've hit your`
template, the ` · resets ` part, the budget's ` · your <limit> resets `
part, the zone's suffix, and its reset formatter's choice of a date past
a day off and its options for a date and for a time of day (core.22,
C.4).

#### Scenario: The pinned release read

- **WHEN** the test reads the program devenv.nix pins, the file its `claude` wrapper runs
- **THEN** each fragment the profile's reading rests on is found in it, and the test names any that is not (C.4)

### Requirement: The credentials pinned to the release the tree holds

A `check-tools` test SHALL require the source the profile's `withheld`
rests on to stand byte for byte in the pinned Claude Code: its lists of
credentials, the memory service's pair, the test of the environment
against the list, the names its child environment drops and the drop,
the hook runner's environment built on that child environment, and the
environment an organization's hook inherits, built by the same builder
(core.22, C.4).

#### Scenario: What the pinned release keeps from its hooks

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment `withheld` rests on is found in it, and the test names any that is not (161, C.4)

### Requirement: The settings' mode passed by --permission-mode

The agent profile SHALL start `claude` with `--permission-mode` and the
value its map gives the settings' mode where they give one, and with no
`--permission-mode` where they give none (162, 169, C.4).

#### Scenario: The command for a stage with no mode

- **WHEN** the profile gives the command for a stage whose settings give no mode
- **THEN** it runs `claude` with no `--permission-mode` (162)

#### Scenario: The command for a stage in edits

- **WHEN** the profile gives the command for a stage whose settings give `edits`
- **THEN** it runs `claude` with `--permission-mode acceptEdits` (S66, 169)

### Requirement: Claude Code's map of flume's modes and its own values

The Claude Code profile SHALL map `plan` to `plan`, `ask` to `manual`,
`edits` to `acceptEdits` and `full` to `bypassPermissions`, and SHALL
take its own values under `claude` in a table of programs, the pinned
2.1.322's `--permission-mode` choices `acceptEdits`, `auto`,
`bypassPermissions`, `manual`, `dontAsk` and `plan`, each passed as
written; any other own value SHALL be refused naming it, `claude` and
the values it names; and it SHALL read the mode back (161, 169, C.4).

#### Scenario: Each of the four

- **WHEN** the profile maps `plan`, `ask`, `edits` and `full`
- **THEN** it gives `plan`, `manual`, `acceptEdits` and `bypassPermissions` (169, C.4)

#### Scenario: Its own value under its name

- **WHEN** the profile maps `{ claude = "auto" }`'s entry, and then `{ claude = "yolo" }`'s
- **THEN** the first gives `auto`, and the second is refused naming `yolo`, `claude` and its six values (169, C.4)

#### Scenario: The mode read back

- **WHEN** the profile reads back `default`, `acceptEdits` and `plan`
- **THEN** it reads `manual`, `acceptEdits` and `plan` (161, C.4)

### Requirement: The modes pinned to the release the tree holds

A `check-tools` test SHALL read the pinned Claude Code and require the
source of its modes to stand byte for byte as the profile's map rests
on it: the release's own modes, its alias reading `manual` as
`default`, the `--permission-mode` option, the hook input's builder
naming the mode, UserPromptSubmit's input built with the session's
mode, and a hook's block holding back the prompt (core.22, C.4).

#### Scenario: The pinned release's modes read

- **WHEN** the test reads the program devenv.nix pins, the file its `claude` wrapper runs
- **THEN** each fragment the map rests on is found in it, and the test names any that is not (169, C.4)

### Requirement: Claude Code's command resumes the session a start carries

Where a start carries a conversation, the Claude Code profile's command
SHALL add `--resume` with the session the start resumes, and SHALL add
neither where the start carries none (88, 179, C.4).

#### Scenario: The command of a carried start

- **WHEN** the profile gives the command for a start resuming the session `s-1`, and for a start resuming none
- **THEN** the first holds `--resume s-1` beside `--plugin-dir`, and the second holds no `--resume` (88, 179)

### Requirement: Claude Code never reaches the person's browser

The Claude Code profile's command SHALL hold `--no-chrome` at each start, one that resumes a session and one on a host that keeps the person's setup among them, so a session gets no tool of the person's browser and asks no question about it.

#### Scenario: The command of any start

- **WHEN** the profile gives the command for a first start, for a start resuming the session `s-1`, and for a start on a host that gives `servers = "account"`
- **THEN** each holds `--no-chrome`

### Requirement: A failed turn's reason gives way to a later message

The Claude Code profile SHALL give as an agent's last words the reason that the StopFailure hook recorded until the agent took another prompt and wrote a message after the failed turn, and then the last such message. A message from before the failed turn SHALL never take the reason's place. The hook SHALL say with the reason how long the transcript was when the turn failed; a reason with no such length SHALL stand (43).

#### Scenario: Last words after a failed turn

- **WHEN** an agent said `half way through the parser`, its turn then failed at a usage limit, and it then took another prompt and said `the parser is done`
- **THEN** its last words are the limit's reason from the failed turn until its second message, and then `the parser is done` (43)

### Requirement: Each start reads only its own part of its transcript

The Claude Code profile SHALL read own work, last words, asking's answer
and a slash command's receipt only from the records its start's
transcript holds past the length the start's first started ack
recorded, and the whole transcript where the file is shorter than that
length (43, 89, 90, 91, C.4).

#### Scenario: A background task the stopped agent left

- **WHEN** a carried start's transcript holds a background shell the stopped agent started and never finished, before the length its started ack recorded, and nothing of the carried agent's own still runs
- **THEN** `own_work` reads no for the carried start (31, 91)

#### Scenario: Last words before the carried agent wrote any

- **WHEN** a carried start's agent stops before it writes a message, and the transcript's last message is the stopped agent's
- **THEN** the carried start's last words are none, and the stopped start's are its own (43)

#### Scenario: A fresh start reads its whole transcript

- **WHEN** a start that carries nothing recorded a length of 0 at its started ack
- **THEN** every reading reads its whole transcript, as before (91)

### Requirement: Claude Code's carry pinned to the release the tree holds

A `check-tools` test SHALL read the pinned Claude Code and require the
source its carry rests on to stand byte for byte: `--resume`'s and
`--fork-session`'s option text, the transcript's folder under the
configuration home's `projects`, and the words it ends with when it
finds no such session (core.22, C.4).

#### Scenario: The pinned release's resume read

- **WHEN** the test reads the program devenv.nix pins, the file its `claude` wrapper runs
- **THEN** each fragment the carry rests on is found in it, and the test names any that is not (C.4)

### Requirement: A reset read as the pinned release's formatter writes it

The Claude Code profile SHALL read a reset's `<when>` as the pinned
release's reset formatter writes it: a time of day being the first such
time no more than a minute before the hook ran, and a date and a time
joined by ` at ` being that date, in the year the hook ran in the zone
where the date names none (151, C.4).

#### Scenario: A reset in the minute the hook ran

- **WHEN** the hook ran 20 seconds past 15:00 UTC and the words say "resets 3pm (UTC)"
- **THEN** `spent` reads yes until 15:00 UTC that day, not the next (151)

#### Scenario: A date with its minutes

- **WHEN** the hook ran on 2026-11-05 in UTC and the words say "resets Nov 12 at 3:30pm (UTC)"
- **THEN** `spent` reads yes until 2026-11-12 at 15:30 UTC (151, C.4)

#### Scenario: A date in another year

- **WHEN** the hook ran on 2026-12-30 in London and the words say "resets Jan 3, 2027 at 9am (Europe/London)"
- **THEN** `spent` reads yes until 3 January 2027 at 09:00 in London (151, C.4)

### Requirement: Claude Code's own settings passed by --settings

The agent profile SHALL write the agent's resolved keys for `claude` with flume's own keys, `crossSessionInbound` as `accept` and those that hold the session to its list, as one JSON object to `own-settings.json` in the start's folder, and start `claude` with `--settings` naming that file. It SHALL never pass a file a layer named. The release lays them over the project's settings (88, 195, 196, C.4; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: The command for a stage with own settings

- **WHEN** the profile gives the command for a stage whose resolved keys for `claude` give `tui = "fullscreen"` from a named file and `statusLine` from a table's `settings`
- **THEN** it runs `claude` with `--settings <folder>/claude/<identity>/own-settings.json` after `--plugin-dir`, its files hold that path with both keys beside flume's own as JSON, and its line names no path of the named file (S100, 196)

#### Scenario: The command for a stage with none

- **WHEN** the profile gives the command for a stage whose settings give `claude` no key
- **THEN** it runs `claude` with `--settings` naming its `own-settings.json`, which holds flume's own keys alone (195)

### Requirement: Claude Code's reserved keys named

The agent profile SHALL name as reserved, each with what owns it, the
keys of Claude Code's settings that the account, the model, the effort,
the mode, the account's sign-in, flume's plugin, a person's consent,
flume's `memories` or the list of what a session holds gives, and take every other key as
written (34, 144, 162, 172, 195, 197; core.12, core.30;
`flume-gives-each-agent-only-the-servers-it-lists`).

#### Scenario: Each reserved key

- **WHEN** the profile's reserved keys are read
- **THEN** they hold `env`, `model`, `effortLevel`, `permissions.defaultMode` by its path, `apiKeyHelper`, `awsAuthRefresh`, `awsCredentialExport`, `gcpAuthRefresh`, `otelHeadersHelper`, `forceLoginMethod`, `forceLoginOrgUUID`, `disableAllHooks`, `skipDangerousModePermissionPrompt`, `skipAutoPermissionPrompt` and `crossSessionInbound`, and, owned by the list of what a session holds, `enableAllProjectMcpServers`, `enabledMcpjsonServers`, `disabledMcpjsonServers`, `allowedMcpServers`, `deniedMcpServers`, `skillOverrides`, `disableBundledSkills`, `enabledPlugins`, and, owned by flume's `memories`, `autoMemoryEnabled`, each with its owner (195, 197)

#### Scenario: A people's settings file

- **WHEN** a host's named file gives `tui = "fullscreen"`, `statusLine`, `hooks`, `env`, `permissions = { allow = ["Bash(git log:*)"], defaultMode = "bypassPermissions" }` and `skipDangerousModePermissionPrompt = true`
- **THEN** the command's file holds `tui`, `statusLine`, `hooks` and `permissions = { allow = ["Bash(git log:*)"] }`, and nothing of the file's `env`, no `defaultMode` and no `skipDangerousModePermissionPrompt` (S100, 195)

#### Scenario: Keys taken as written

- **WHEN** the profile is asked to take `statusLine`, `tui`, `hooks`, `permissions = { allow = ["Bash(git log:*)"] }` and `spinnerTipsEnabled = false`
- **THEN** it takes them, and its command's file holds each as written (195)

### Requirement: A repository's tagline reaches Claude Code's settings file

Claude Code's `attribution`, its commit and pull request text and its
session link, SHALL be an own setting like any other: given by a
repository's layers for every kind, taken whole, and written into the
`--settings` file of each agent of that repository as the layer wrote
it, with nothing of flume's added to it or read in it; a repository no
layer gives it for SHALL get no `attribution` from flume (195, C.4).

#### Scenario: A fork that carries no tagline

- **WHEN** the host's `[repositories."<fork>".agents.programs.claude.settings]` gives `attribution = { commit = "", pr = "", sessionUrl = false }`, and a fix and a chore run in the fork
- **THEN** the `--settings` file of every stage of each holds `attribution` as `{"commit":"","pr":"","sessionUrl":false}`, the stand-in read it, and status names `programs.claude.settings.attribution` from `host-repository` (S102, 195)

#### Scenario: A repository's own words from its file

- **WHEN** the repository's `.config/flume.toml` gives `[agents.programs.claude.settings] attribution = { commit = "Assisted-by: Claude Code", pr = "" }` and no host table gives `attribution`
- **THEN** a fix's `--settings` file holds that `attribution` as written, and status names it from `repository` (S102, 195, C.2)

#### Scenario: A repository nothing names

- **WHEN** no layer gives `attribution` and no other own setting for a fix's repository
- **THEN** the fix's agent starts with no `--settings`, and the stand-in read no `attribution` but its account's (S102, 195)

### Requirement: Own settings pinned to the release the tree holds

A check-tools test SHALL find in the pinned Claude Code, byte for byte,
the `--settings <file-or-json>` option and its words, its sources'
order with `flagSettings` after the user's, the project's and the local
settings, the merge that joins a source's lists with those beneath it,
each reserved key as its settings schema names it, and the
`attribution` schema's commit and pull request texts, each saying an
empty string hides attribution, naming any it does not find (195, C.4;
core.22).

#### Scenario: The pinned release read

- **WHEN** the test reads the program the `claude` wrapper from devenv.nix execs
- **THEN** every fragment of the profile's settings stands in it (C.4)

### Requirement: Claude Code reads a session live from its records

The Claude Code profile SHALL answer live runs, naming each process,
where a `sessions/<pid>.json` under a home it is given, each account's
`CLAUDE_CONFIG_DIR` or the login environment's `~/.claude`, names the
session its start's started ack names, and a process of the host runs
with its `pid` started at its `procStart`. A record whose process is
gone or started otherwise SHALL count nothing (207, C.4).

#### Scenario: A session record and its process

- **WHEN** a scratch home's `sessions/<pid>.json` names the session with the `pid` and `procStart` of a process the test runs
- **THEN** live answers runs with that process; once the process ends, it answers none, the record still on disk (207, C.4)

#### Scenario: A reused process id

- **WHEN** the record names a `pid` the host runs, started at another time than its `procStart`
- **THEN** live answers none (207)

### Requirement: Claude Code reads a session live from the host's processes

The Claude Code profile SHALL answer live runs, naming each process,
where a process of the host whose program is `claude` holds the session
after `--resume` or `-r` in its arguments, under whatever home (207,
C.4).

#### Scenario: A resume under a home not given

- **WHEN** a process `claude --resume <session>` runs under a home the profile is not given
- **THEN** live answers runs with that process (207, S117)

### Requirement: Claude Code's live says what it cannot read

The Claude Code profile SHALL answer live unknown where a home's
`sessions` folder exists and cannot be read, naming `CLAUDE_CONFIG_DIR`
and no path, or where the host's processes cannot be listed, naming
them (207; core.30).

#### Scenario: A sessions folder that cannot be read

- **WHEN** a home's `sessions` folder exists and cannot be read
- **THEN** live answers unknown, naming `CLAUDE_CONFIG_DIR` and no path (207; core.30)

### Requirement: Claude Code's live pinned to the release the tree holds

A `check-tools` test SHALL read the pinned Claude Code and require the
source its live rests on to stand: the session record's fields
`sessionId`, `pid` and `procStart`, its `sessions` folder under the
configuration home, and `--resume`'s short form `-r` (core.22, C.4).

#### Scenario: The pinned release's session record read

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment live rests on is found in it, and the test names any that is not (C.4)

### Requirement: Claude Code tells its agent what a found is

Claude Code's way to stop short SHALL be the same for every start, and
SHALL say to run `flume needs "<words>"` when the agent cannot go on
without an answer, saying what it needs, and `flume needs --found
"<words>"` when it found work a stage before its own must do again,
saying what it found, and then to stop (28, 41, 131; core.31).

#### Scenario: The words a fix's code is told

- **WHEN** the profile's way to stop short is asked for the agent of a fix's code stage and for a change's verify stage
- **THEN** each is the same text, which names `flume needs --found` for work a stage before this one must do again, and holds neither "cannot deliver past" nor anything of either agent's identity (28, 41; core.31)

### Requirement: The way to stop short tells of a set

An agent profile's way to stop short SHALL name `flume needs --set
<file>`, and `--set -` for standard input, for a question whose answers
can be picked or that has more than one part, and `flume needs --help`
for the form (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: The words an agent is told of a set

- **WHEN** Claude Code's way to stop short is asked for
- **THEN** its text names `flume needs --set <file>`, `--set -` and `flume needs --help`

### Requirement: The settings' effort passed by --effort

The agent profile SHALL start `claude` with `--effort` and the
settings' effort where they give one, and with no `--effort` where they
give none (197, C.4).

#### Scenario: The command for a stage with no effort

- **WHEN** the profile gives the command for a stage whose settings give no effort
- **THEN** it runs `claude` with no `--effort` (197)

#### Scenario: The command for a stage at xhigh

- **WHEN** the profile gives the command for a stage whose settings give the model `opus` and the effort `xhigh`
- **THEN** it runs `claude` with `--model opus --effort xhigh` (S103, C.4)

### Requirement: Claude Code takes the pinned release's five efforts

The Claude Code profile SHALL take `low`, `medium`, `high`, `xhigh` and
`max`, the pinned 2.1.322's `--effort` words, and SHALL refuse any
other, naming it, `claude` and the five; and SHALL name
`CLAUDE_CODE_EFFORT_LEVEL` as the variable its program reads over
`--effort` (197, C.4).

#### Scenario: Each of the five, and two the release reads otherwise

- **WHEN** the profile is asked of `low`, `medium`, `high`, `xhigh`, `max`, `med` and `ultracode`
- **THEN** it takes the first five, and refuses `med` and `ultracode`, each naming it, `claude` and the five (197, C.4)

### Requirement: Claude Code's effortLevel is flume's effort's

The Claude Code profile SHALL reserve its settings' `effortLevel` with
the owner flume's `effort`, beside `model`: a layer's `settings` that
writes it SHALL be refused naming the key and its owner, and a named
file's SHALL be left out and named in status; `modelSettings` and
`maxEffortLevel` SHALL NOT be reserved (195, 197, C.4).

#### Scenario: effortLevel written in a table

- **WHEN** the host's `[agents.programs.claude.settings]` gives `effortLevel = "xhigh"`
- **THEN** every launch and start of an agent on Claude Code is refused naming `effortLevel`, `host` and flume's `effort` (195, 197)

#### Scenario: effortLevel in a named file

- **WHEN** the host's `[agents.programs.claude]` names a file giving `effortLevel`, `maxEffortLevel` and `tui`
- **THEN** the agent's `--settings` file holds `maxEffortLevel` and `tui`, and status names `effortLevel` left out with the file, `host` and flume's `effort` (195)

### Requirement: The efforts pinned to the release the tree holds

A `check-tools` test SHALL read the pinned Claude Code and require the
source the profile's efforts rest on to stand byte for byte: the
`--effort` option with its words, the release's list of the five, the
variable read over it, and `effortLevel`'s declaration in the settings
schema (core.22, C.4).

#### Scenario: The pinned release's efforts read

- **WHEN** the test reads the program devenv.nix pins, the file its `claude` wrapper runs
- **THEN** each fragment the efforts rest on is found in it, and the test names any that is not (197, C.4)

### Requirement: Claude Code's windows read from what its plugin kept

Claude Code's profile SHALL build the agent seam's windows: the report
`flume hook usage` kept beside the start's record, with the time the
hook took it and the session the start's started ack names; none yet
where the record is readable and holds none; unknown where the record
cannot be read. It SHALL say that it reports windows (171, 174, 211,
C.4).

#### Scenario: The seam's windows scenarios

- **WHEN** the agent seam's windows scenarios run against Claude Code's profile, each report kept as `flume hook usage` keeps it
- **THEN** `reports_windows` answers offered, and `windows` reads none yet, then each report with the start's session, and unknown in another place's folder (211)

#### Scenario: The engine's form read

- **WHEN** a report's windows are the engine's `five_hour` 23.5 resetting at `2026-11-05T17:00:00.000Z`, `seven_day` 7 with no `resetsAt`, and a gateway's `spend_limit` 112
- **THEN** the profile reads `five_hour` 2350 hundredths resetting at that moment, `seven_day` 700 with no reset, and `spend_limit` 10000 (211, C.4)

### Requirement: Claude Code's conversation read from its started word

The Claude Code profile SHALL give a start's conversation as the
session its word that it started names, read from its record in the
place's own folder, and none where the start has said nothing yet; a
profile that reads none SHALL give none (217, 128).

#### Scenario: The conversation of a started agent

- **WHEN** the profile reads a start whose word that it started names the session `s-1`, and a start that has said nothing
- **THEN** it gives `s-1` for the first and none for the second (217)

### Requirement: Claude Code's configuration home is CLAUDE_CONFIG_DIR

The Claude Code profile SHALL name `CLAUDE_CONFIG_DIR` as the variable
whose value is an account's configuration home, the folder Claude Code
keeps its settings and sign-in in, so status gives each Claude Code
account the `CLAUDE_CONFIG_DIR` its variables give, and none where they
give none (56, 144, C.4).

#### Scenario: The variable the profile names

- **WHEN** the Claude Code profile is asked which variable names an account's configuration home
- **THEN** it names `CLAUDE_CONFIG_DIR` (C.4)

#### Scenario: Claude Code accounts' homes in the built binary's status

- **WHEN** a host's pool declares the Claude Code accounts work-1, whose `env` gives `CLAUDE_CONFIG_DIR = "~/.claude-work-1"` and `CLAUDE_CODE_OAUTH_TOKEN`, and work-2, whose `env` gives neither, and `flume status --json` and `flume status` are run with the host user's `HOME` a scratch folder
- **THEN** the JSON form's `host.pools[0].accounts` give work-1 `home` the scratch folder's `.claude-work-1` and work-2 `home` `null`, the person's form gives `configuration home` with that folder under work-1's line, and neither form gives the token's value (56, C.4; core.30)

### Requirement: The hooks' inputs pinned to the release the tree holds

A `check-tools` test SHALL require the source the plugin's hooks read
of their inputs to stand byte for byte in the pinned Claude Code: the
input every hook is built on, with its session and its transcript, and
each event's input with the fields the hooks read, SessionStart's,
StopFailure's and SessionEnd's naming no mode (116, 134, 161, C.4;
core.22, core.39).

#### Scenario: What the pinned release hands its hooks

- **WHEN** the test reads the program devenv.nix pins
- **THEN** it finds SessionStart's input with its source, PreToolUse's, PermissionRequest's and PostToolUse's each with its tool and the tool's input, Stop's with whether a stop hook already blocked it, StopFailure's with its error and its words, and SessionEnd's with its reason, and names any it does not (C.4)

### Requirement: The hooks' answers and the plan's tool pinned to the release the tree holds

A `check-tools` test SHALL require the source of how the pinned Claude
Code reads a SessionStart hook's and a UserPromptSubmit hook's context
and a PreToolUse hook's refusal, and of `ExitPlanMode`'s input, its plan and its plan's file,
which the asking mark keeps, to stand byte for byte in the pinned
release (43, 90, 108, C.4; core.22, core.39).

#### Scenario: What the pinned release reads of the hooks' answers

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment is found in it, and the test names any that is not (C.4)

### Requirement: The command's options pinned to the release the tree holds

A `check-tools` test SHALL require the source the profile's command
rests on to stand byte for byte in the pinned Claude Code:
`--plugin-dir`, which loads a plugin for the session alone; `--model`;
and the file `--append-system-prompt-file` names read as
`--append-system-prompt`'s text is, with the words the release ends
with where no such file is (35, 148, C.4; core.22, core.39).

#### Scenario: What the pinned release takes of the command

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment the command rests on is found in it, and the test names any that is not (C.4)

### Requirement: The folder-trust dialog pinned to the release the tree holds

A `check-tools` test SHALL require the source the profile's folder-trust
question rests on to stand byte for byte in the pinned Claude Code: the
dialog's choices, its refusal listed first and in focus and
`Yes, I trust this folder` its confirming choice, and the mark of the
choice in focus; and the screens the profile's own tests read SHALL be
the pinned release's, with and without its warning that the folder's
settings pre-approve tools (34, C.4; core.22, core.39; record 0018).

#### Scenario: What the pinned release asks in a folder new to it

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment the folder-trust question rests on is found in it, and the test names any that is not (34, C.4)

### Requirement: The trust question answered in the forms flume knows

The profile SHALL name the forms of Claude Code's trust question that a
terminal answers yes, each by its whole lines: "Yes, I trust this folder"
under "Accessing workspace:" (2.1.322) or "Trust this folder?" (2.1.355),
and "Yes, I trust this repository" under "Trust this repository?". It SHALL
name no other form
(`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`).

#### Scenario: Each form, with and without the warning

- **WHEN** a screen of 2.1.322 or 2.1.355 asks in one of these forms, with or without its warning about pre-approved tools, whole or wrapped by a narrow pane, naming the place or its repository
- **THEN** it reads as the question, its yes choice in focus only once its line carries the mark

#### Scenario: A form that asks for more

- **WHEN** the screen asks "Trust this repository and your home folder?" or whether to trust every worktree listed, whole or wrapped
- **THEN** it reads as a question flume does not answer

### Requirement: The paths a trust question may name

The profile SHALL name the paths the trust question may name: the place,
and the repository the place was cut from, by the path flume holds and by
the folder of its common git directory, a bare clone's own
(`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`).

#### Scenario: A place cut from a bare clone, or reached through a link

- **WHEN** the question names a bare clone's git directory, or the resolved path of a repository or a place that flume holds through a link
- **THEN** it reads as the question

### Requirement: The guard names the commands it refuses

The PreToolUse hook SHALL refuse a shell command that runs `sluice
submit`, `wt submit`, `wt merge` or `git push`. Its words SHALL say that
flume submits the place. Status SHALL list each refusal (116).

#### Scenario: An agent runs wt merge

- **WHEN** the PreToolUse hook gets `wt merge main`
- **THEN** it refuses the command with words that say that flume submits the place, and status lists the refused act

### Requirement: Claude Code's profile builds every part

Claude Code's profile SHALL build every part of the agent seam that a profile may degrade, each from Claude Code's own record or its plugin's hooks. So status SHALL name no part of a Claude Code agent degraded, and the core SHALL read none of its parts from its terminal or from flume's launcher (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: Claude Code's parts

- **WHEN** the profile test `claude_code_builds_every_part` asks Claude Code's profile for its parts
- **THEN** each of the fifteen is built and none is degraded, and it offers send-back and on-quiet and gives a channel for notices, reports windows and reads its mode back

#### Scenario: The seam's parts scenarios

- **WHEN** the agent seam's scenarios run against Claude Code's profile in `the_profile_passes_the_agent_scenarios`
- **THEN** the parts scenarios pass, each of its answers agreeing with its parts

### Requirement: Claude Code takes every model name

Claude Code's profile SHALL take every name as its model, since its release's model names are open, and its command SHALL pass the agent's entry by `--model` as written. Its program's kind SHALL be `claude` (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A table's entry passed by --model

- **WHEN** the profile test `the_command_passes_a_models_entry` asks the profile of `opus` and of `claude-opus-4-5[1m]`, and for the command of a stage whose settings hand it the entry `opus` of `{ claude = "opus", codex = "gpt-5.5" }`
- **THEN** it takes each name, and runs `claude` with `--model opus` and no other model

### Requirement: The guard acts only in a place's own session

The PreToolUse hook SHALL refuse a submit, merge or push only in a session whose start names the place's branch, which the agent's command names only for a place that has a branch. In a standing role's session, whose place has no branch, and in a session flume did not start, it SHALL refuse nothing and record nothing. The merge queue, not the guard, keeps a place's agent from submitting (`a-worktree-names-its-one-submitter`).

#### Scenario: A standing role's push and submit

- **WHEN** the unit test `a_start_with_no_branch_is_not_guarded` runs the PreToolUse hook for a start of flume's whose environment names no branch, with `git push origin HEAD` and then with `sluice submit main --no-wait`
- **THEN** it allows each, and records no refusal

#### Scenario: The command names the branch only where the place has one

- **WHEN** the unit test `the_command_names_the_places_branch_only_where_it_has_one` builds the agent's command for a fix on `fix/one` and for a standing role's place, which has no branch
- **THEN** the first command's environment names `FLUME_BRANCH` as `fix/one`, and the second names no `FLUME_BRANCH`

#### Scenario: A place's agent is still guarded

- **WHEN** the hooks test `an_agent_tries_to_push` runs the PreToolUse hook for a fix's agent with `git add -A && git push origin HEAD`
- **THEN** it refuses the command, and status lists the refused act

### Requirement: The Claude Code profile names each task of its own work

The Claude Code profile SHALL give each task of its own work that runs, read from the start's own part of the transcript: a shell or an agent started in the background and not finished, a shell Claude Code moved there at its bound among them, by its task's id, with the `description` of the call that started it and that call's time by the host's clock, each none where the transcript gives none (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A shell moved into the background at its bound

- **WHEN** the unit test `a_shell_moved_into_the_background_is_named` reads a transcript whose Bash call `Pin resvg and add export`, made at `2026-12-11T23:42:03.770Z`, timed out after 120 000 milliseconds into the background task `bxkqrt10o`, with no notification of its end
- **THEN** own work reads yes and its one task is `bxkqrt10o`, described `Pin resvg and add export`, since `2026-12-11T23:42:03Z`; once the transcript holds the task's notification, it names none

### Requirement: The guard refuses a call to a remote where the host's fetcher is sluice

The PreToolUse hook SHALL refuse a shell command that runs `git fetch`, `git pull`, `git ls-remote` or `git remote update`, wherever the line runs it, where the host's managed configuration names sluice as the host's fetcher, whatever the place's binding names, and record the refusal. It SHALL read that fact from the host's fetcher that reads each act's base. Status SHALL list it among the place's refused acts (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: An agent fetches

- **WHEN** the hooks test `an_agent_tries_to_fetch` runs the PreToolUse hook for a fix's agent over the fakes, whose fake fetcher names the refresh `fetcher-refresh` and whose merge queue names the refresh `queue-refresh`, with `git fetch origin main`
- **THEN** it refuses the command, status lists `git fetch` under the place's `refused_acts`, and the place is still at its code stage

#### Scenario: A merge queue that names no refresh

- **WHEN** the hooks test `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` runs the PreToolUse hook for a fix's agent with `git fetch origin main`, the fake merge queue set to keep no copy and the fake fetcher naming `fetcher-refresh`
- **THEN** it refuses the command, and status lists `git fetch` under the place's `refused_acts`

#### Scenario: The core reads the host's fetcher

- **WHEN** the hooks test `the_core_answers_what_keeps_a_places_copy` asks the core what keeps a fix's place's copy as it was launched, then for a place that does not stand, then with the fake merge queue set to keep no copy, then with the fake fetcher set to fetch for flume itself
- **THEN** the answers are kept with `queue-refresh` and the merge queue's copy of `origin` aged at the host's clock; kept with `fetcher-refresh` and copies that could not be read, naming that no such place stands; kept with `fetcher-refresh` and the fake fetcher's copies; and not kept

#### Scenario: Each call to a remote wherever a line runs it

- **WHEN** the unit test `calls_to_a_remote_are_found_wherever_a_line_runs_them` reads `git fetch`, `git -C ../x -c a.b=c fetch --all`, `git pull --rebase`, `git ls-remote --symref origin HEAD`, `git remote update`, `git remote -v update origin`, `cd x && git fetch`, `devenv shell -- git pull`, `timeout 30 git ls-remote origin`, `bash -c 'git fetch && git merge FETCH_HEAD'` and `echo $(git ls-remote origin)`
- **THEN** each names its act: `git fetch`, `git pull`, `git ls-remote` or `git remote update`

#### Scenario: A mention or a read of the copy is no call to a remote

- **WHEN** the unit test `no_mention_or_read_of_the_copy_is_a_call_to_a_remote` reads `git merge origin/main`, `git log origin/main`, `git remote -v`, `git remote add mirror ../m`, `echo 'git fetch'`, `grep -n "git pull" README.md`, `git help fetch`, `git log --grep fetch`, `git commit -m 'fetch the base'` and `sluice refresh main`
- **THEN** it names no act for any of them

### Requirement: A refusal of a call to a remote names the refresh and the copy's age

The words of a refused call to a remote SHALL name the act, say that the host's fetcher alone calls the remote, and name the refresh and each copy of the place's repository as `flume status` prints it: the place's merge queue's refresh and copies where its merge queue names a refresh, else the host's fetcher's. Where the copies could not be read, the words SHALL say so, with why, and still name the refresh.

#### Scenario: The refusal's words

- **WHEN** `an_agent_tries_to_fetch` reads the refusal, the fake merge queue keeping the copy of `origin` last fetched at a time it gives
- **THEN** the words name `git fetch`, `queue-refresh`, and `copy of origin: fetched` with that time, and do not name `fetcher-refresh`

#### Scenario: The host's fetcher's refresh

- **WHEN** `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` reads the refusal, the fake fetcher keeping the copy of `origin` last fetched at a time it gives
- **THEN** the words name `git fetch`, `fetcher-refresh`, and `copy of origin: fetched` with that time

#### Scenario: Copies that could not be read

- **WHEN** the hooks test `a_refusal_names_copies_that_could_not_be_read` runs the PreToolUse hook with `git pull` for a fix's agent, the fake merge queue's copies set to could not be read with its words
- **THEN** it refuses the command, its words name `git pull`, `queue-refresh` and the fake's words, and status lists `git pull`

### Requirement: A call to a remote goes where flume fetches for itself

The PreToolUse hook SHALL let a call to a remote go, and record nothing, where the host's managed configuration names `git` as the host's fetcher or names none, whatever the place's merge queue names; and where flume's core cannot be built, or was built with no host's fetcher (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: A host whose fetcher is flume's own

- **WHEN** the hooks test `a_fetch_goes_where_flume_fetches_for_itself` runs the PreToolUse hook for a fix's agent with `git fetch origin main`, the fake fetcher set to fetch for flume itself and the fake merge queue naming `queue-refresh`
- **THEN** it allows the command, and status lists no refused act

#### Scenario: A merge queue that keeps no copy

- **WHEN** `a_fetch_goes_where_flume_fetches_for_itself` then sets the fake merge queue to keep no copy and runs `git fetch origin main` again, the fake fetcher still set to fetch for flume itself
- **THEN** it allows the command, and status lists no refused act

### Requirement: The guard of a call to a remote acts only in a place's own session

The PreToolUse hook SHALL refuse a call to a remote only in a session whose start names the place's branch, as it refuses a push. In a standing role's session, whose place has no branch, and in a session flume did not start, it SHALL refuse no call to a remote and record nothing.

#### Scenario: A standing role's fetch

- **WHEN** the unit test `a_start_with_no_branch_is_not_guarded` runs the PreToolUse hook for a start of flume's whose environment names no branch, with `git fetch origin` and with `git pull`
- **THEN** it allows each, and records no refusal

### Requirement: No layer holds flume's notices back

Claude Code's profile SHALL reserve the key `crossSessionInbound` for flume's notices: a table's `settings` or a launch that gives it SHALL be refused naming that owner, and a named file's SHALL be left out, so a notice gets in with nothing for a host to set (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key`).

#### Scenario: The key reserved

- **WHEN** the profile test `claude_code_reserves_the_setting_that_lets_notices_in` asks Claude Code's profile for its reserved keys, and for the command of a start whose layers give none
- **THEN** `crossSessionInbound` is among them, owned by flume's notices, and the command's file holds it as `accept`

### Requirement: A stricter setting leaves a notice unread

A `crossSessionInbound` of the program's managed policy, or a stricter one of a repository's own Claude Code settings, stands over flume's `accept`. A notice such a setting holds or refuses SHALL be treated as any that no one read: posted again at its times, status giving the message noticed and read by nothing (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A notice taken and never read

- **WHEN** the engine scenario `messages: an unread notice is posted again after twice as long each time` has the channel take each notice of a message that no inbox, wait or start reads
- **THEN** each repeat is posted at its time, and the message stays owed to the agent's address

### Requirement: Claude Code's record keeps the inbox its session last reported

The profile's `SessionStart` and `UserPromptSubmit` hooks SHALL keep, in the start's record, the address that `CLAUDE_CODE_MESSAGING_SOCKET` gives them, with when, the last report standing, only where `FLUME_SECRET` is the start's secret. They SHALL keep nothing of `CLAUDE_CODE_MESSAGING_TOKEN`, in no file and no log (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Two reports

- **WHEN** the hooks test `the_hooks_keep_the_inbox_the_session_last_reported` runs the session's start hook with one address and a token, then the prompt's hook with another address
- **THEN** the record gives the second address with its time, and no file under the scratch state directory holds the token

#### Scenario: Another start's secret

- **WHEN** the same test runs the session's start hook with a secret that is not the start's
- **THEN** the record keeps the address it had

### Requirement: Claude Code's channel is its session inbox

The profile SHALL post a notice as one line of JSON, a user's message from `flume`, to the inbox its start last reported, within two seconds, and answer posted once the line is written whole. Where no address was reported, or the inbox is gone, refuses or takes longer, it SHALL answer not reached, saying why and naming no path (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Posted

- **WHEN** the profile test `claude_code_posts_a_notice_to_its_sessions_inbox` listens on a Unix socket of its own, reports it as a start's inbox and posts a notice
- **THEN** the listener reads one line, the JSON of a user's message whose content is the notice and whose `from` is `flume`, and the profile answers posted

#### Scenario: Not reached

- **WHEN** the profile test `claude_code_says_why_its_inbox_is_not_reached` posts with no address reported, to an address whose socket is gone, and to a listener that reads nothing
- **THEN** each is answered not reached within its bound, with words that name no path

### Requirement: The prompts of a session read from its transcript

The profile SHALL give each prompt of a start's whole transcript with its key, the digest that its received ack has, its words with the paste tags off, when it was sent, a queued one's when it was queued, and whether a person typed it, which only the `human` origin of its record says. It SHALL read a line posted to the session's inbox taken where a record from then on holds its words (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: Prompts of each kind

- **WHEN** the profile test `the_prompts_of_a_session_say_who_sent_each_and_when` reads a transcript with a typed prompt, a pasted one, a queued one, a line of the inbox and the end of a task
- **THEN** the first three read typed, each at its time and whole, the others read sent by something else, and the posted line reads taken only from its time on

### Requirement: The inbox is pinned to the release the tree holds

A `check-tools` test SHALL find in the pinned Claude Code, byte for byte, the variable that names a session's inbox, the fields of the line it reads and the `crossSessionInbound` setting as its schema names it with its three values, naming any it does not find (core.22, C.4).

#### Scenario: The pinned release's inbox read

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment the profile's channel rests on stands in it

### Requirement: Claude Code loads what its start lists and no other

A start of Claude Code with a list SHALL load no setting of the person's own, SHALL give the program the tools, the servers and the plugins of its list alone, and SHALL turn off each skill, command and sub-agent of the program and of the repository that the list does not name. The repository's own settings SHALL stay in force.

#### Scenario: The command of a listed start

- **WHEN** the profile gives the command for a stage that names the repository's skill `one`, in a repository that also holds the skill `two` and the command `go`
- **THEN** it gives `--setting-sources project`, `--strict-mcp-config` with a file of the start's own, `--tools` with the program's names of the stage's tools, one `--plugin-dir` for each plugin, and settings that turn off `two`, `go` and the program's own skills, and not `one`

#### Scenario: A prompt after a list

- **WHEN** the command carries its prompt as an argument
- **THEN** no option that takes a list of values stands right before the prompt

#### Scenario: A sub-agent named

- **WHEN** a stage names the sub-agent `Explore`
- **THEN** the tool that starts sub-agents is given, and every other sub-agent that the program, the repository or a plugin holds is denied

#### Scenario: A host that keeps the person's setup

- **WHEN** the host gives `servers = "account"`
- **THEN** the command holds none of these options, one `--plugin-dir` for flume's plugin, and settings with `crossSessionInbound` and the two of auto memory alone of flume's own

### Requirement: The servers of a start are written whole

A listed start SHALL be given one file of servers: flume's own and those of the repository's `.mcp.json`, flume's first where two have one name (`a-server-name-comes-from-the-first-level-that-gives-it`). The tool that finds a server's tools SHALL be given with them, so that their descriptions wait until they are asked for.

#### Scenario: A repository with servers

- **WHEN** the repository's `.mcp.json` gives `docs`
- **THEN** the start's file holds `flume` and `docs`, and the tools hold the one that finds tools

#### Scenario: A file that does not read

- **WHEN** the repository's `.mcp.json` is no JSON
- **THEN** the stage is refused naming the file and the fault

### Requirement: A plugin gives its hooks and its named skills

For each plugin of a listed start, flume's own among them, the profile SHALL make a folder of the start's own that holds the plugin's manifest, its hooks and what they run, and the named skills and sub-agents alone, and SHALL load that folder. It SHALL change nothing in the plugin's own folder.

#### Scenario: One skill of three

- **WHEN** a plugin holds three skills, a command, a server and hooks, and the stage names one of the skills
- **THEN** the start's folder for it holds that skill and each file that the hooks run, and neither the other two, the command nor the server

### Requirement: Each hook that guards the work stands at the start

A listed start SHALL hold Boom's hooks at the session's start and before an edit where it is given Boom's plugin, Sluice's at the session's start and before a shell command where it is given Sluice's, every hook of flume's own plugin, and the terminal's own hook, which goes into flume's settings for the start. One that is missing SHALL refuse the start before anything opens, naming the hook, its plugin and its event.

#### Scenario: Boom at the session's start

- **WHEN** a start uses Boom's plugin
- **THEN** its folder for the plugin gives `boom hook session-start` at `SessionStart`, and a plugin without it refuses the start naming Boom and `SessionStart`

#### Scenario: Boom before an edit

- **WHEN** a start uses Boom's plugin
- **THEN** its folder gives `boom hook pre-tool-use` at `PreToolUse` for `Edit` and `Write`, and a plugin without it refuses the start naming Boom and the edit

#### Scenario: Sluice at the session's start

- **WHEN** a start uses Sluice's plugin
- **THEN** its folder gives `scripts/session-context.sh` at `SessionStart`, the script there, and a plugin without either refuses the start naming Sluice and `SessionStart`

#### Scenario: Sluice before a shell command

- **WHEN** a start uses Sluice's plugin
- **THEN** its folder gives `scripts/guard.sh` at `PreToolUse` for `Bash`, the script there, and a plugin without either refuses the start naming Sluice and the shell command

#### Scenario: flume's own

- **WHEN** a listed start is made
- **THEN** its folder for flume's plugin gives each event that `plugins/claude/hooks/hooks.json` gives, and its hooks module

#### Scenario: The terminal's

- **WHEN** the terminal gives a hook, and a layer's own settings give a `SessionStart` hook too
- **THEN** the start's settings hold both

### Requirement: A person's instruction file comes whole

A listed start SHALL load the instruction file of the account's configuration home and the repository's, each whole. The first SHALL stand word for word at the head of the standing prompt's file. No start SHALL add a folder to the session, since the program asks whether its person trusts one. An import of the person's file SHALL NOT be taken in, and the start's record SHALL name each that is there.

#### Scenario: The person's file

- **WHEN** the account's configuration home holds a `CLAUDE.md`
- **THEN** the file that `--append-system-prompt-file` names holds that text once, ahead of the start's standing prompt with the layers' separator between them, and the command holds no `--add-dir`

#### Scenario: No file of the person's

- **WHEN** the home holds no `CLAUDE.md`
- **THEN** the standing prompt's file holds the start's standing prompt alone, and the start goes on

#### Scenario: An import of the person's file

- **WHEN** the person's `CLAUDE.md` names a file that is there as `@<path>`, outside code
- **THEN** the start's record and status name that import as not taken in

#### Scenario: A person's file that does not read

- **WHEN** the person's `CLAUDE.md` is there and does not read as text
- **THEN** the start is refused before anything opens, naming the file

### Requirement: Claude Code's auto memory follows memories

Each start of Claude Code, with a list or with its person's setup, SHALL give `autoMemoryEnabled` and `CLAUDE_CODE_DISABLE_AUTO_MEMORY` in the start's settings as `memories` says, since the variable wins over the key. They SHALL stand over what the account's settings and environment say. With `memories` as `"program"`, a listed start SHALL keep the account's `autoMemoryDirectory`.

#### Scenario: Off over an account that has it on

- **WHEN** `memories` is `"off"`, and the account's environment gives `CLAUDE_CODE_DISABLE_AUTO_MEMORY` as `0`
- **THEN** the start's settings give `autoMemoryEnabled` false and that variable as `1`, and the notes' folder is as it was

#### Scenario: On over an account that has it off

- **WHEN** `memories` is `"program"`, and the account's settings give `autoMemoryEnabled` false and an `autoMemoryDirectory`
- **THEN** the start's settings give `autoMemoryEnabled` true, the variable as `0` and the account's `autoMemoryDirectory`

### Requirement: A layer that writes autoMemoryEnabled is told of memories

A table of own settings that gives `autoMemoryEnabled` SHALL be refused in words that name `memories` and give the one line to write in its place, `"off"` for false and `"program"` for true. A named file's SHALL be left out, as each reserved key of a file is.

#### Scenario: In a table

- **WHEN** the host's `[agents.programs.claude.settings]` gives `autoMemoryEnabled = false`
- **THEN** each start is refused in words that name the key and `memories`, and say to write `memories = "off"` in `[agents]` in its place

#### Scenario: In a named file

- **WHEN** a host's named file gives `autoMemoryEnabled = true`, and no layer gives `memories`
- **THEN** the start goes on with memories off

### Requirement: A start that asks nothing opens with no dialog

Where a listed start runs in the mode that asks nothing, the profile SHALL read in the account's own settings file whether the person consented to that mode, and pass the consent on only where they did. Where they did not, or the file does not read, the start SHALL be refused before anything opens, in words that name the key, the file and how a person gives it. The same holds for the mode that decides for itself and its own key.

#### Scenario: The person consented

- **WHEN** the account's settings hold `skipDangerousModePermissionPrompt = true`, and the stage's mode is `full`
- **THEN** the start's settings hold the key as true

#### Scenario: The person did not

- **WHEN** the account's settings do not hold the key, and the stage's mode is `full`
- **THEN** the stage is refused in words naming the key and the file, no terminal opens, and flume writes nothing to the file

#### Scenario: A mode with no such dialog

- **WHEN** the stage's mode is `edits`, and the account's settings hold no such key
- **THEN** the start goes on, and its settings do not hold the key

### Requirement: An account's settings still sign it in and guard it

A listed start SHALL pass on from the account's settings file its sign-in keys, its permission rules and its style of answers, a layer's own value of a key first, and SHALL give the variables of its `env` to the program's environment. flume SHALL write no value of `env` to a file, a record or status, and no such variable SHALL stand over one that flume or a drive variable sets.

#### Scenario: An account that signs in through its settings

- **WHEN** the account's settings file gives `env` with a provider's variables and `awsAuthRefresh`
- **THEN** the program's environment holds the variables, its settings hold `awsAuthRefresh`, and no file of the start and no status holds a value of the variables

#### Scenario: A rule that denies

- **WHEN** the account's settings deny a command
- **THEN** the start's settings deny it too

#### Scenario: A variable that flume sets

- **WHEN** the `env` gives `FLUME_PLACE`
- **THEN** the program's environment holds flume's value

### Requirement: flume starts the Claude Code program itself

A listed start SHALL run the Claude Code program and never a host's shell script that adds arguments to it. Where the first program of the name on `PATH` is such a script, flume SHALL take the next that is none. Where there is none, or the settings name a script by its path, the start SHALL be refused, naming the script.

#### Scenario: A host's script first

- **WHEN** `PATH` gives a shell script `claude` that adds a `--plugin-dir`, and after it the program
- **THEN** the start runs the program

#### Scenario: Only a script

- **WHEN** `PATH` gives that script alone
- **THEN** the stage is refused naming the script and the setting `program`

### Requirement: A listed start's options are pinned to the release the tree holds

A `check-tools` test SHALL find in the pinned Claude Code each option, variable and settings key by which a listed start holds its session to its list, and name any that it does not find.

#### Scenario: What the pinned release takes of a listed start

- **WHEN** the test reads the program that devenv.nix pins
- **THEN** each of them stands in it
