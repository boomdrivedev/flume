# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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

A listed start SHALL hold Boom's hooks at the session's start and before an edit where the repository uses Boom, Sluice's at the session's start and before a shell command where Sluice is its merge queue, every hook of flume's own plugin, and the terminal's own hook, which goes into flume's settings for the start. One that is missing SHALL refuse the start before anything opens, naming the hook, its plugin and its event.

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
