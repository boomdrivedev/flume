# Design

## Context

See proposal.md, "Why". The design rests on these claims:

- `an-agents-settings-give-it-its-places-drive`, which this change proposes to Boom with the design: a host's agent settings name variables of an agent's environment that flume sets to the place's drive, so a tool the agent runs reads that drive's records; flume names no tool in doing so.
- `boom-takes-its-drive-from-drive-boom-drive-or-local@e388e3fec8b2`: boom reads its drive from `--drive`, else `BOOM_DRIVE`, which a launcher sets, else `local`. It is the first tool that reads a drive from a variable, and the reason for the change. flume's code never names it.
- `a-places-drive-is-the-one-its-launch-names@74e78ea32aaa`: a place keeps the drive that its launch names, else `local`. `PlaceRecord.drive` holds it, and `drive::drive_of` reads it.
- `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment@60884385afb8`: a drive variable is part of the agent's place, which its settings name. The design reads it within this claim, and the variable carries nothing of the caller's session.
- `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order@0dd280c10b28`: `drive_variables` is one more setting, taken whole from the first layer that gives it, and read from the host as it stands at each start.
- `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one@edb806d92643` and `a-kind-names-nothing-a-host-owns@c0da0b4619fd`: an account's variables, the host's alone, sign an agent in. A kind and a repository name no environment.
- `code-outside-a-profile-names-no-tool@689dfd51f07b` and `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34`: flume's code, tests and pages name no tool's variable. The tests and the pages use `TOOL_DRIVE` and `OTHER_DRIVE`.
- `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word@8f6a38f996b9`: the start's record covers the drive variables.
- `a-launch-fixes-what-its-place-runs@85e2be778812` and `a-launch-carries-its-callers-settings-holds-recipients-and-mark@6322a8211982`: a launch carries a caller's settings. It carries no drive variables (decision 2).

The design departs from two claims, and the change proposes a new version of each with `an-agents-settings-give-it-its-places-drive` as its cause:

- `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order` says "The environment is the account's alone." With this change, the environment beyond the login environment is the account's variables, flume's own variables and the drive variables that the host's layers name. The new version lists drive variables among the settings and says so.
- `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one` says "The account's variables are the agent's whole environment beyond that login environment", and names as a break "an agent whose environment holds a variable that its account does not give". flume's own variables already depart from these words. The new version names flume's own variables and the drive variables beside the account's.

What flume has today, on this change's base:

- `Settings` in `crates/flume-seams/src/kinds.rs` holds `program`, `model`, `effort`, `instructions`, `beside`, `mode`, `session`, `programs`, `keep_open` and `hibernate_after`. `under` takes each whole from the settings over it.
- `crates/flume/src/host/config.rs` reads each agents table of the host through `agent_settings`: `[agents]`, `[agents.streams.<stream>]`, `[kinds.<kind>.agents]` and its stages, `[repos."<repository>".agents]`, `[repos."<repository>".kinds.<kind>.agents]` and its stages. `refuse` names a key that a table does not take.
- `Engine::resolve` in `crates/flume-core/src/settings.rs` folds the layers and writes `from`, each setting with its `Given` layer. Status gives `from`.
- At a claim, `crates/flume-core/src/start.rs` builds `env` from `account_env` of the chosen account, or an empty map under no pool, and an `Err` there refuses the stage. `start_record` digests each variable of `env` with `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`. The `AgentClaim` carries `env` to the agent's profile, whose `command` copies it into the `AgentCommand` beside flume's own variables.
- `crates/flume/src/commands/launch.rs` reads `--agent` keys and refuses any other naming the settings it takes. `crates/flume/src/profiles/kinds/weir/mod.rs` refuses `env`, `keep_open` and `hibernate_after` in a declaration's agents table.

## Goals / Non-Goals

**Goals:**

- A tool that an agent runs reads the place's drive from a variable that the host's operator names, with no word of the tool's in flume.
- The setting behaves as every other setting of the host's layers: resolved at each start, given with its layer, checked before anything holds it.

**Non-Goals:**

- A command stage's run. It runs `/bin/sh` with flume's own variables and no agent's settings, and gets no drive variable.
- Any other fact of the place as a variable: its repository, its base or its stream.
- A variable that flume names for every tool, such as a `FLUME_DRIVE` that each tool reads. See decision 1.
- The roles file of the host. Its runs' agents take the settings that a launch gives, so it refuses `drive_variables` as it refuses any other key. A role's place still takes the host's agents tables, `drive_variables` among them.
- Status of the variables' values. Status gives the place's drive and the setting, and that is enough to read each value.

## Decisions

### 1. The host's settings name the variables, and flume gives each the place's drive

Each agents table of the host may give `drive_variables`, a list of names. At each start flume sets each name in the agent's environment to the id of the place's drive.

- Not taken: flume sets `BOOM_DRIVE`. flume's core would name a tool, against `code-outside-a-profile-names-no-tool`, and no seam binds boom.
- Not taken: flume sets a variable of its own, `FLUME_DRIVE`, for every agent, and each tool reads it. Each tool would then name flume. boom's decision already names `BOOM_DRIVE`, which a launcher sets.
- Not taken: an account's `env` gives the drive. An account serves the places of every drive of its pool, so one value cannot be each place's drive.
- Not taken: a table that maps each variable to a fact of the place, such as `variables = { BOOM_DRIVE = "drive" }`. The drive is the one fact that a tool asks for, and a list says it with no vocabulary of facts.

### 2. The setting is the host's alone

`drive_variables` resolves from the host's five layers, in the order of `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`, a stage's own first in each. A repository's settings and a kind's declaration fail to read where they give it, as `a-kind-names-nothing-a-host-owns` and `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order` refuse an environment there. A launch's `--agent drive_variables=…` is refused too, naming the field and saying that the host's configuration gives it. flume's default layer gives none.

The local layer of the host's configuration sets a kind's agents table, and so may set a kind's `drive_variables`, as for any key of that table.

- Not taken: the launch gives it, as it gives `keep_open`. The variable names a tool of the host, and the host knows which tools it runs. A caller on another host does not.

### 3. The list is taken whole, and an empty list gives none

A table's list replaces each farther layer's list, as every setting is taken whole. `drive_variables = []` in a nearer table gives no drive variable where a farther table gives one. Each name is checked when the host's configuration is read:

- It is a string that matches `[A-Za-z_][A-Za-z0-9_]*`.
- It is not given twice in one list.
- It is not a name that flume or the terminal sets for every agent: one that starts `FLUME_`, `PATH`, `SHELL`, `OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT`. `start_record::TERMINALS_OWN` and `TELEMETRYS_OWN` list the last four.

A fault refuses the configuration as any fault of the managed layer does, naming the table, `drive_variables` and the name. A local layer at fault is not taken.

### 4. The variables join the environment at the claim, before the record

In `start.rs`, once `env` holds the chosen account's variables, or none under no pool, flume adds each drive variable with the place's drive, `drive::drive_of(&held.place)`. The same `env` then goes to `start_record`, to `kind_started`, to the profile's `carry` and to the `AgentClaim`. So every agent profile passes the variables with no change of its own, the record holds their digests, and the agent's word is taken only where they match. A profile's `command` puts flume's own variables over `env`, and decision 3 keeps the names apart.

Where the account's `env` already names a drive variable, the claim refuses the stage with an `Err` of the form that `account_env` gives for a variable that the login environment lacks: the stage, the account, the variable and the layer that gave `drive_variables`. The stage waits for a retry, which takes the host's configuration as it stands then.

- Not taken: the drive's value replaces the account's. The account's value may sign its program in, or point a tool at a drive that the operator meant. A silent choice hides the conflict.
- Not taken: the profile adds the variables. Each profile would repeat one rule of flume's, and the record would miss them.

### 5. Status gives the setting with its layer

`Engine::resolve` writes `drive_variables` into `from` with its layer, its value the names as JSON text, `["TOOL_DRIVE","OTHER_DRIVE"]`, so status gives it with its layer as it gives `keep_open`. The start's held settings keep `drive_variables`, and a held state written before reads none. Status gives no `env.<name>` entry for a drive variable. It gives the place's drive beside the setting.

- Not taken: an `env.<name>` entry of the layer, with `<set>`. The value is no secret, and status already gives the drive.

## Risks / Trade-offs

- [A name such as `HOME` or the account's configuration home given as a drive variable breaks the agent's program.] → An account that gives the same name refuses the stage (decision 4). Otherwise the name is the operator's word, and the agent's program reports its own failure.
- [A host names a variable that no tool on it reads.] → The agent's environment gains one variable that nothing reads. Nothing else changes.
- [A place of `local` sets each variable to `local`.] → boom reads `local` where the variable is unset, so the value is the same as no variable.
- [A held state written before this change has no `drive_variables` in its starts.] → It reads as none, and status gives none for those starts.
