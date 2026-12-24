# Spec Delta

## MODIFIED Requirements

### Requirement: The host's configuration

The host's configuration SHALL be read from
`$XDG_CONFIG_HOME/flume/config.toml` at every start: `[host]` `max_agents`,
`multiplexer` and `pool`; `[streams.<stream>]`; `[pools.<pool>]`; agents'
model, mode and instructions by kind and by repository and kind, each
with `.stages.<stage>`; and `[[selectors]]`, and no
`[roles]` (193). A key left out SHALL be no bound, the printed command,
no stream, pool or settings (32, 70, 105, 143, 144, 162, C.7).

#### Scenario: A bound stated

- **WHEN** the configuration states `[host] max_agents = 2`
- **THEN** the host's bound reads two

#### Scenario: Settings for a kind and for a repository's kind

- **WHEN** the configuration gives `[kinds.change.agents] model = "opus"` and `[repositories."/r".kinds.change.agents.stages.verify] model = "sonnet"`
- **THEN** the host's settings for change@1 in `/r` read `opus` for the kind at the host-kind layer and `sonnet` for verify at the host-repository layer, and for change@1 elsewhere only `opus` (32, C.7)

#### Scenario: C.7's example

- **WHEN** the configuration is C.7's example, with streams `work` and `personal`, pools `work` and `personal`, and a selector of `match = { repository = "~/Code/acme" }` with `stream = "work"`
- **THEN** acme's places read the stream `work` from `host-repository` and the pool `work` from the stream, whose accounts read work-1, bounded at four, then work-2, each with its `CLAUDE_CONFIG_DIR` under the host user's home (143, 144, C.7)

#### Scenario: A configuration that refuses

- **WHEN** the configuration gives a stream `pool = "missing"` that no `[pools]` table declares, or a pool `strategy = "round-robin"`
- **THEN** every launch and start is refused naming the key, and status says the host's configuration cannot be read (4, C.7)

### Requirement: A mode in the host's agents tables

A mode in an agents table of the host's configuration SHALL be read as
one of flume's four or a table of programs whose entries are strings,
and any other SHALL refuse the configuration naming the table and
`mode` (162, 169, C.7).

#### Scenario: A mode for a kind and a table for a repository's stage

- **WHEN** the configuration gives `[kinds.fix.agents] mode = "edits"` and `[repositories."/r".kinds.fix.agents.stages.code] mode = { claude = "auto" }`
- **THEN** the host's settings for fix@1 in `/r` read `edits` for the kind at the host-kind layer and the table for code at the host-repository layer (32, 162, C.7)

#### Scenario: A mode that is neither

- **WHEN** the configuration gives `[kinds.fix.agents] mode = "auto"`, or `mode = 3`, or `mode = { claude = 3 }`
- **THEN** every launch and start is refused naming `kinds.fix.agents` and `mode` (162, 169, C.7)

### Requirement: Own settings in the host's agents tables

Every agents table of the host's configuration SHALL read `programs`, a
table of entries each with `file` and `settings`, kept as JSON values,
and any other shape SHALL refuse the configuration naming the table and
`programs` (195, C.7).

#### Scenario: Own settings for a kind and for a repository's stage

- **WHEN** the configuration gives `[kinds.fix.agents.programs.claude.settings] tui = "fullscreen"` and `[repositories."/r".kinds.fix.agents.stages.code.programs.claude] file = "fix-code.json"`, a file beside the configuration giving a `statusLine`
- **THEN** the host's settings for fix@1 in `/r` read `tui` at `host-kind` and, for code, the file's `statusLine` at `host-repository` with the file's path (32, 195, C.7)

#### Scenario: A programs that is no table of entries

- **WHEN** the configuration gives `[agents] programs = "claude"`, or `[agents.programs] claude = 3`
- **THEN** every launch and start is refused naming the table and `programs` (C.7)

### Requirement: The host's table for every kind of a repository

The host's configuration SHALL read `[repositories."<repository>".agents]`,
settings for every agent of every kind in that repository, by its
location as `[repositories."<repository>"]` is, giving `model`, `effort`,
`mode`, `instructions` and `programs` as the host's kind tables do. A
`program`, `env`, `beside`, `stages` or `streams` there SHALL refuse
the configuration naming the table and the key (32, 195, 197, C.7).

#### Scenario: A fork's table for every kind

- **WHEN** the configuration gives `[repositories."~/Code/upstream-fork".agents.programs.claude.settings] attribution = { commit = "", pr = "", sessionUrl = false }`
- **THEN** the host's settings for every kind of the repository at `~/Code/upstream-fork`, under the host user's home, read `attribution` as written, at the `host-repository` layer beneath its kinds' tables (S102, 32, C.7)

#### Scenario: A repository's table that names a stage

- **WHEN** the configuration gives `[repositories."/r".agents.stages.code] model = "opus"`, or `[repositories."/r".agents] program = "claude"`
- **THEN** every launch and start is refused naming `repositories."/r".agents` and the key (C.7)

### Requirement: An effort in the host's agents tables

An effort in an agents table of the host's configuration SHALL be read as a string, or a table of programs whose entries are strings, each kept as written, in every agents table the host's configuration holds, and as a key the local layer may set over the managed one. Any other value, a table that names no program among it, SHALL refuse the configuration naming the table and `effort` (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: An effort for a kind and one for a repository's stage

- **WHEN** the configuration gives `[kinds.fix.agents] effort = "high"` and `[repositories."/r".kinds.fix.agents.stages.code] effort = { claude = "xhigh" }`
- **THEN** the host's settings for fix@1 in `/r` read `high` for the kind at the host-kind layer and the table for code at the host-repository layer

#### Scenario: An effort for every agent from the local layer

- **WHEN** the managed layer gives `[agents] effort = "medium"` and the local layer gives `[agents] effort = "high"`
- **THEN** the host's settings for every agent read `high` at the host layer, and status names the local layer as where it came from (32, 197, C.7)

#### Scenario: An effort that is no word

- **WHEN** the configuration gives `[kinds.fix.agents] effort = 3`, or `effort = {}`, or `effort = { agent = 3 }`
- **THEN** every launch and start is refused naming `kinds.fix.agents` and `effort`

### Requirement: A model in the host's agents tables

A model in an agents table of the host's configuration SHALL be read as a string, or a table of programs whose entries are strings, each kept as written, in every agents table the host's configuration holds, and as a key the local layer may set over the managed one. Any other value, a table that names no program among it, SHALL refuse the configuration naming the table and `model` (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: A model for a kind and a table for a repository's stage

- **WHEN** the unit test `the_hosts_tables_give_a_model_or_a_table_of_programs` reads a configuration giving `[kinds.fix.agents] model = "sonnet"` and `[repositories."/r".kinds.fix.agents.stages.code] model = { claude = "opus", codex = "gpt-5.5" }`
- **THEN** the host's settings for fix@1 in `/r` read `sonnet` for the kind at the host-kind layer and the table for code at the host-repository layer

#### Scenario: A model that is neither

- **WHEN** the same test reads `[kinds.fix.agents] model = 4`, then `model = {}`, then `model = { claude = 4 }`
- **THEN** each is refused naming `kinds.fix.agents` and `model`

### Requirement: keep_open in the host's agents tables

The host's configuration SHALL read `keep_open` in every agents table it
reads, for a repository, a kind, a stream and every agent, and in each
`.stages.<stage>` table, in its managed layer and its local one over
it, as a whole number and one unit, `s`, `m`, `h`, `d` or `w`, kept as
written, and SHALL refuse any other value, a table of programs among them, naming
the table and the key (32, 198, C.7).

#### Scenario: A time for a kind and for one stage

- **WHEN** the configuration gives `[kinds.change.agents] keep_open = "30m"` and `[kinds.change.agents.stages.verify] keep_open = "0s"`
- **THEN** it reads `30m` for change's agents and `0s` for verify's, each as written (32, C.7)

#### Scenario: A time for a stream and for every agent

- **WHEN** the configuration gives `[agents.streams.work] keep_open = "10m"` and `[agents] keep_open = "45m"`
- **THEN** it reads `10m` for the stream `work`'s agents and `45m` for every agent, each as written (32, C.7)

#### Scenario: A time in another form

- **WHEN** the configuration gives `[kinds.fix.agents] keep_open = "an hour"`
- **THEN** the configuration is refused naming `kinds.fix.agents.keep_open` and the forms it takes (C.7)

#### Scenario: A table of programs

- **WHEN** the configuration gives `[agents] keep_open = { claude = "1h" }`
- **THEN** the configuration is refused naming `agents.keep_open` and that it is one time for every program (198, C.7)

### Requirement: The host's span for an end

The host's configuration SHALL read `[host] ends_expire` as `keep_open`
is written, from the managed layer alone, giving a week where it is
not given, refusing `0s` and any other form naming the key, and status SHALL give it with its layer (43, 56,
C.7; core.45; weir 104).

#### Scenario: A span stated

- **WHEN** the managed layer gives `[host] ends_expire = "48h"`
- **THEN** the host's span reads 172800 seconds from the managed layer, and an end read then expires 48 hours after it was read; `"2d"` reads the same

#### Scenario: No span stated

- **WHEN** neither layer gives `ends_expire`
- **THEN** the host's span reads 604800 seconds, flume's own

#### Scenario: A span refused

- **WHEN** the managed layer gives `[host] ends_expire = "0s"`, or `"48"`
- **THEN** the configuration is refused naming `host.ends_expire`, as any `[host]` key out of its form is (4, C.7)

#### Scenario: A span in the local layer

- **WHEN** only the local layer gives `[host] ends_expire = "1h"`
- **THEN** the local layer is not taken, status naming the key, and the span reads a week (C.7; core.45)

### Requirement: A pool's strategy and threshold in the configuration

The host's configuration SHALL read a pool's `strategy`, `fill-first`,
`least-busy` or `most-left`, and its optional `threshold`, a whole
number from 1 to 100, in the managed layer alone, and an account's
`name`, `program`, `env`, `max_agents` and `usage`, kept as written and
given among the values as `<set>`; it SHALL refuse an empty `usage`,
every word an account does not hold, naming the account and the key, and
any other value of the pool's keys, naming the key (144, 184, 185, C.7).

#### Scenario: A most-left pool

- **WHEN** the configuration gives `[pools.work] strategy = "most-left"`, `threshold = 85`, an account `{ name = "work-1", program = "claude" }` and an account `{ name = "work-2", program = "claude", usage = "~/.local/state/usage/work-2.json" }`
- **THEN** the pool reads most-left with a threshold of 85, work-1 names no `usage`, and work-2 its `usage` as written (184, C.7)

#### Scenario: C.7's example

- **WHEN** the configuration is C.7's example, its accounts of `work` naming no reading
- **THEN** each of work-1 and work-2 reads, and `work` reads fill-first with a threshold of 100 (185, C.7)

#### Scenario: An account naming usage

- **WHEN** the configuration gives an account `{ name = "work-1", program = "claude", usage = "~/.local/state/usage/work-1.json" }`; then `usage = ""`; then `usage = 7`
- **THEN** the first reads, the configuration's values giving `pools.work.accounts[0].usage` as `<set>` and never the path; the second is refused as `[pools.work.accounts[0]] usage is empty`, and the third as `[pools.work.accounts[0]] usage is not a string` (184, C.7)

#### Scenario: Values that refuse

- **WHEN** a pool gives `threshold = 0`, then `101`, then `"90%"`, or `strategy = "round-robin"`
- **THEN** every launch and start is refused naming the key, and the strategy's words name fill-first, least-busy and most-left (4, C.7)
