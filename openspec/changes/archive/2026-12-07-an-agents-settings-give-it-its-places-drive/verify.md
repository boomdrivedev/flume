# Verify

The verify stage of `an-agents-settings-give-it-its-places-drive`, on
`change/an-agents-settings-give-it-its-places-drive` at `6a59a08da`, cut
from `bolt/flume-gives-each-agent-its-places-drive`, 2026-12-07.

The work holds: the whole checks pass, OpenSpec reads every task done
and the change valid, and the work meets every requirement and scenario
of the change's specs.

## The whole checks

`sluice exec bolt/flume-gives-each-agent-its-places-drive`, run once,
exit 0: `passed: 11 tasks`, `recorded 11 results under their keys for
6a59a08`. The tasks are the gate's `check-static` for the projects the
branch affects:

| task | outcome |
|---|---|
| `root:format` | passed |
| `nix:typecheck` | passed |
| `seams:format`, `seams:lint` | passed |
| `fakes:lint` | passed |
| `core:format`, `core:lint` | passed |
| `conformance:format`, `conformance:lint` | passed |
| `flume:format`, `flume:lint` | passed |

## OpenSpec

- `openspec instructions apply --change an-agents-settings-give-it-its-places-drive --json`:
  `state` `all_done`, the 12 tasks of `tasks.md` each `done: true`.
- `openspec validate an-agents-settings-give-it-its-places-drive --strict`:
  `Change 'an-agents-settings-give-it-its-places-drive' is valid`.

## The tasks' own checks

Each task's check, run as the task names it, through `sluice exec
bolt/flume-gives-each-agent-its-places-drive --`:

| task | check | outcome |
|---|---|---|
| 1.1 | `cargo test -p flume-seams settings_take_drive_variables_whole` | 1 passed |
| 1.2 | `cargo test -p flume --lib a_hosts_drive_variables` | 2 passed |
| 3.2 | `cargo test -p flume --lib an_agents_drive_variables_with_their_layer` | 1 passed |
| 4.1 | `cargo test -p flume --lib a_launchs_drive_variables_are_refused` | 1 passed |
| 4.2 | `cargo test -p flume --test profiles drive_variables_refuse_the_launch_naming_the_field` | 2 passed |
| 1.3, 2.1–2.3, 3.1 | `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` | 1 passed, the suite's scenarios each held |
| 5.1 | `moon run conformance:coverage` | passed (cached for these inputs): every clause cited by the suite's 1418 scenarios |
| 5.2 | `moon run site:build` | passed (cached for these inputs) |

## Requirements and scenarios

### drive-variables (new)

**The host's agents tables give drive variables.**
`crates/flume/src/host/config.rs` `drive_variables_of` reads the key in
every agents table that `agent_settings` reads: `[agents]`,
`[agents.streams.<stream>]`, `[kinds.<kind>.agents]` and its stages,
`[repos."<repository>".agents]` and `[repos."<repository>".kinds.<kind>.agents]`
and its stages. `Settings::under` takes the list whole, an empty one
among them, and `Engine::resolve` writes `drive_variables` into `from`
with its layer. The conformance scenarios of
`crates/flume-conformance/src/engine/agent_settings.rs` hold each
scenario:

- "From the host's kind": `drive_variables_from_the_hosts_kind`, `["TOOL_DRIVE"]` from `host-kind`.
- "A stage's own before its kind's": `drive_variables_a_stages_own_before_its_kinds`, code `TOOL_DRIVE` and verify `OTHER_DRIVE`, each from `host-kind`.
- "The host's kind before its stream": `drive_variables_the_hosts_kind_before_its_stream`.
- "An empty list before a farther layer": `drive_variables_an_empty_list`, `[]` from `host-repository` with no variable opened, and `["TOOL_DRIVE"]` from `host` where another repository's is `[]`.
- "Read at each start": `drive_variables_read_at_each_start`, code's start keeps and opens with `TOOL_DRIVE`, verify's with `OTHER_DRIVE` alone.

**Each drive variable holds the place's drive.** `settings::with_drive`
adds each name to `env`, set to `drive::drive_of(place)`, in
`start.rs` after the account's variables, or none under no pool, and
before `kind_started`, `start_record`, the profile's `carry` and the
`AgentClaim` read `env`.

- "A place of an attached drive": `drive_variables_of_an_attached_drive`, `TOOL_DRIVE` and `OTHER_DRIVE` each `drv-a` beside `ACCOUNT_HOME`.
- "A place of local": `drive_variables_of_local`, `TOOL_DRIVE` `local`.
- "Under no pool": `drive_variables_under_no_pool`, no account and `TOOL_DRIVE` `drv-a`.

**flume sets no drive variable of its own.** No `Settings` layer gives
`drive_variables` by default, and the branch names no tool's variable
outside `openspec/`: neither the code, the tests nor the pages name
boom or its variable.

- "No layer gives one": `drive_variables_from_no_layer`, the account's `ACCOUNT_HOME` alone, no value `drv-a`, and no `drive_variables` in status or the start.

**A drive variable flume cannot set refuses the configuration.**
`drive_variables_of` refuses a value that is no list, an element that
is no string, a name outside `[A-Za-z_][A-Za-z0-9_]*`, a name that
starts `FLUME_` or is one of `TERMINALS_OWN` or `TELEMETRYS_OWN`, and a
name given twice, each naming `<table>.drive_variables` and the name.
A local layer at fault is not taken, naming the fault.

- "A name that is no variable's", "A name flume sets", "Not a list of names": `a_hosts_drive_variables_that_do_not_read_are_refused` in `config.rs`, over `TOOL-DRIVE`, `1DRIVE`, `""`, `TOOL DRIVE`, `FLUME_DRIVE`, `PATH`, `SHELL`, `TRACEPARENT`, `OTEL_RESOURCE_ATTRIBUTES`, a string, a name twice, `[1]` and a table.

**A drive variable its account gives refuses the stage.** `with_drive`
returns an `Err` naming the stage, the account, `env.<name>` and the
layer that gave `drive_variables`, which refuses the stage at its start.

- "An account that gives the drive": `drive_variables_an_account_gives`, code refused naming `TOOL_DRIVE`, `work-1`, `code` and `the layer host`, no agent opened, a retry with nothing mended opens none, and a retry once the host gives none opens code with the account's `TOOL_DRIVE` `drv-b`.

### account-pools (modified)

**A stage's pool.** The requirement keeps its two scenarios, and "No
pool anywhere" reads "no account's variable". `start.rs` gives an agent
under no pool an empty `env` before the drive variables join it.

- "No pool, and a drive variable": `no_pool_and_a_drive_variable` in `engine/account_pools.rs`, no account, `TOOL_DRIVE` `drv-a` alone beside the fake agent's own, and no `env.` entry in status.

### start-integrity (added)

**A start's record holds each drive variable.** `start_record` digests
each variable of `env`, which holds the drive variables by then.

- "A drive variable's digest": `a_drive_variables_digest` in `engine/start_integrity.rs`, the record's `TOOL_DRIVE` the digest of `drv-a` and not of `local`, and the agent's word naming `TOOL_DRIVE` different not taken, the stage `Starting` and status' unsettled read naming `TOOL_DRIVE`.

### place-status (added)

**Status gives an agent's drive variables with their layer.** The JSON
form gives `from.drive_variables` with its layer and the held settings'
`drive_variables`; the person's form prints each `from` entry, so
`drive_variables = [...] (from <layer>)`.

- "From the host's kind": `drive_variables_from_the_hosts_kind` in `engine/place_status.rs`, `["TOOL_DRIVE","OTHER_DRIVE"]` from `host-kind`, the drive `drv-a`, the account's `ACCOUNT_HOME` alone in `env`, and no `drive_variables` for a fix given none. `an_agents_drive_variables_with_their_layer` in `print.rs` holds the person's form.

### kinds-profile (added)

**A declaration gives no drive variables.** `map_agent` in
`crates/flume/src/profiles/kinds/weir/mod.rs` pushes a problem naming
`<at>.drive_variables` and that the host gives it.

- "A repository's drive variables": `a_repositorys_drive_variables_refuse_the_launch_naming_the_field`, for `[kinds.fix.agents]` and `[agents]`, no place made.
- "A kind's drive variables": `a_kinds_drive_variables_refuse_the_launch_naming_the_field`, for a package's stage, a repository's stage and a kind's agents table.

### command-line (added)

**launch gives no drive variables by --agent.** `launch.rs` refuses
`[<stage>.]drive_variables…` naming the field and that the host's
configuration gives it; `SETTINGS` does not name it.

- "A launch that names a drive variable": `a_launchs_drive_variables_are_refused`, for every stage, for `code`, for a list and for a dotted key.

## Pages

`site/src/content/docs/reference/configuration.md` gives
`drive_variables` among each host agents table's keys, its refusals,
the account that gives a name and the layers that give none.
`site/src/content/docs/guides/agent-settings.md` gives it in the table
of settings and in "The place's drive" with
`[agents] drive_variables = ["TOOL_DRIVE"]`. Neither names a tool's
variable.

## Claims

The design's claim `an-agents-settings-give-it-its-places-drive@5f9099bfa4c4`
and the new versions of the two claims it departs from,
`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order@13e7fc686038`
and `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one@311fc9ffbc97`,
are proposed in Boom and wait on the person's acceptance
(`boom accept --cause an-agents-settings-give-it-its-places-drive@5f9099bfa4c4`).
