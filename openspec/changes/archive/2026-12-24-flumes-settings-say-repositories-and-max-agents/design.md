# Design

## Context

Flume reads its settings on a computer from `~/.config/flume/config.toml`, the managed layer, and `config.local.toml`, the local one (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`). `crates/flume/src/host/config.rs` reads both. Today it says this of a key that it does not know:

| Where the key is | Today |
|---|---|
| The top of the file, `[host]`, an agents table, a kind's or a repository's table | Nothing |
| A label's table, a stream's table for a kind or a stage | Each start that reads the table is refused |
| A stream, a pool, an account, a selector, `[telemetry]`, `[set]`, a source's file | The file is refused, naming the first such key |
| The local layer | The layer is not taken |

## Goals / Non-Goals

**Goals:** the two new names, and `multiplexer` alone for `[host] terminal`; one refusal that names every key to change; a unit on each length of time; an order of release in which nothing stops.

**Non-Goals:**

- `.config/flume.toml` and the kinds, whose keys `flume-refuses-a-key-that-a-kind-does-not-have` covers.
- A time given to a command, such as `--stall-after 90` or `--agent keep_open=0`. `a-length-of-time-is-a-whole-number-and-one-unit` covers commands too, and this change leaves that part of it open. It is of the settings on a computer.
- A stream's `points` and `pace`, which the accepted table of new names does not list.
- The names of JSON fields and of Rust types.

## Decisions

### 1. One pass judges a file's keys before anything reads a value

A new file, `crates/flume/src/host/known_keys.rs`, holds the tree of the keys that Flume knows, and walks a parsed layer against it. The pass runs first on the managed layer and first on the local one, and gives every fault that it finds: an unknown key, an old key, a length of time with no unit, an old path in `[host] pin`, and a stream or a label in a kind's or a repository's table. `old_keys_refused` moves into it. Where it finds none, the reader goes on as today, and a value of the wrong type is refused as today, the first one alone.

The tree marks two things beside a key: a table whose names the writer chooses (a stream, a pool, a kind, a stage, a label, a repository, a program), and a value that the pass never enters (`programs.<program>.settings`, `env`, `[telemetry.attributes]`, `[set] tools`, and `model`, `effort` and `mode`, whose tables name programs and which the reader judges).

| Table | Keys |
|---|---|
| top of the file | `host`, `streams`, `pools`, `selectors`, `kinds`, `repositories`, `agents`, `telemetry`, `set` |
| `[host]` | `max_agents`, `multiplexer`, `view`, `terminal_app`, `pool`, `ends_expire`, `max_settles`, `readers_with_storage`, `clones`, `main_checkouts`, `fetcher`, `inbox`, `sources`, `pin` |
| `[streams.<stream>]` | `max_agents`, `priority`, `pool`, `threshold`, `session`, `multiplexer`, `view`, `terminal_app`, `title`, `labels`, `kinds` |
| a stream's label | `owed`, `reserved` |
| a stream's kind; its stage | `session`, `stages`; `session` |
| `[pools.<pool>]`; its account | `strategy`, `threshold`, `accounts`; `name`, `program`, `env`, `max_agents`, `usage` |
| a selector; its `match` | `match`, `stream`, `label`; `repository`, `kind` |
| `[kinds.<kind>]` | `agents` |
| `[repositories."<repository>"]` | `agents`, `kinds` |
| an agents table | `model`, `effort`, `mode`, `instructions`, `keep_open`, `hibernate_after`, `drive_variables`, `programs`; `stages` in a kind's; `streams` in `[agents]` |
| an agent program | `file`, `settings` |
| `[telemetry]`; `[set]` | `send`, `collector`, `service`, `traces`, `metrics`, `logs`, `attributes`; `version`, `tools` |

*Alternative*: a check in each function that reads a table. Each would stop at its first fault, so a person would mend a file one key at a time.

### 2. The words

One line, the faults joined by `; `, after the file's path, since some readers of a refusal keep one line of it. Each names the table, the key and what to write:

```text
/home/dev/.config/flume/config.toml: [host] agents is now max_agents; [streams.work] agents is now max_agents; [repos."acme/web"] is now [repositories."acme/web"]; [agents] keep_open = "0" has no unit: write "0s"; [host] max_setles is no key of Flume's: the closest is max_settles; [streams.work] colour is no key of Flume's: the table takes max_agents, priority, pool, threshold, session, multiplexer, view, terminal_app, title, labels and kinds
```

- The closest key comes from the crate `strsim`, already in `Cargo.lock`. A key is close at a `jaro_winkler` of 0.8 or more. Of the close ones, the fewest edits win (`osa_distance`), then the nearest length, so `modle` gives `model` and not `mode`.
- `[host] terminal` is an old key, `[host] terminal is now multiplexer`, also beside a `multiplexer`: `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format` has Flume read the newest name alone.
- The faults stand in the order of their keys in the file.
- What sits under `[repos]` is judged as if under `[repositories]`, so its own faults are named in the same refusal, by the path to write.
- A stream or a label in a kind's or a repository's table keeps its words, which give the selector to write.
- A key that has words of its own today keeps them in place of a closest key: `program`, `env`, `beside`, `stages` and `streams` where an agents table cannot hold them, a kind's table among them, and `[roles]`. The checks that `[telemetry]`, `[set]`, a stream, a pool, an account and a selector had of their own go, since the pass judges all of them.
- `session` in an agents table was passed over, and is now an unknown key: a stream's table names a session.
- An agent program's settings can hold a secret. The words give the value of a length of time alone, where it is a text or a whole number, and of no other key. Two things are given beside it: the match that names a selector, by its `repository` and `kind` alone, and the stream or the label in the selector to write.

### 3. The local layer

A local layer with any fault of the pass is not taken, and the status gives the same line in `fault`, beside `keys` as today. The keys that a local layer may set are the same, a stream's `agents` as `max_agents`.

### 4. An unknown key no longer waits for a start

`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused` has the file refused, so `unknown` goes from `KindSessions`, `StageSession` and `Share` in `crates/flume-seams/src/host.rs`, with the three refusals in `crates/flume-core/src/room.rs` that read it. Labels owed more than a stream's bound, and a label that holds more than it is owed, still refuse each start.

### 5. Lengths of time

weir's crate is to hold the one reader (`a-length-of-time-is-a-whole-number-and-one-unit`), and has none at `3577fc4c`, the main that this is built against. Until it has one, `crates/flume-seams/src/lib.rs` holds `read_time`, which takes a whole number and one of `s`, `m`, `h`, `d` and `w`. A later change calls weir's in its place.

- `read_time` reads `keep_open`, `hibernate_after` and `ends_expire`, and the `keep_open` of a source's roles file, which is a settings file too.
- `read_span` stays for a command's times.
- A place keeps its `keep_open` and `hibernate_after` as written, and Flume reads them again later (`hibernate_after` in `crates/flume-core/src/end.rs`, `keep_open` in `agent_acts.rs`). The value comes from the settings or from a launch, so `read_kept_time` takes what either reader takes. Without it, a kept `"2d"` would read as no time, and become the default hour.
- `ends_expire = "0s"` is refused, since an end expires after at least a second.
- `an-agent-that-needs-an-answer-is-kept-open-for-a-time` spells no time as `0`. This design keeps its meaning and writes it `"0s"`, as the newer rule on lengths of time has it.

### 6. What JSON gives

Every field keeps its name: `agents` of a stream, `bound`, `running`, `configuration.values[].key`. The *value* of `key` is where the setting stands in the file, so it reads `streams.work.max_agents` and `repositories."acme/web".agents.model`. A reader takes it back to the file, and the old path would name a key that Flume refuses. No reader in our repositories asks for a changed path: crew reads the `instructions` keys under `kinds` and `agents` alone.

### 7. Flume's Nix module

`nix/modules/options.nix` declares `host.max_agents`, a stream's and an account's `max_agents`, and `repositories`. It declares no `host.terminal`, as today. Its `span` takes `0*[1-9][0-9]*[smhdw]`. A key that it does not declare still passes to the file, for Flume to refuse. The fixture `nix/tests/every-key.nix` sets `kinds.change.undeclared`, which Flume now refuses, so it goes.

### 8. A whole file, before and after

Before, as the last release with no selectors reads it:

```toml
[host]
agents = 8
multiplexer = "herdr"
pin = ["streams.work.agents"]

[streams.work]
agents = 5
priority = 10
pool = "work"

[streams.work.labels.operation]
owed = 2

[pools.work]
strategy = "fill-first"
accounts = [
  { name = "work-1", program = "claude", agents = 4 },
  { name = "work-2", program = "claude" },
]

[agents]
keep_open = "0"

[kinds.fix]
label = "operation"

[kinds.fix.agents]
model = "sonnet"

[repos."acme/web"]
stream = "work"

[repos."acme/web".kinds.fix.agents]
model = "opus"
```

After:

```toml
[host]
max_agents = 8
multiplexer = "herdr"
pin = ["streams.work.max_agents"]

[streams.work]
max_agents = 5
priority = 10
pool = "work"

[streams.work.labels.operation]
owed = 2

[pools.work]
strategy = "fill-first"
accounts = [
  { name = "work-1", program = "claude", max_agents = 4 },
  { name = "work-2", program = "claude" },
]

[agents]
keep_open = "0s"

[kinds.fix.agents]
model = "sonnet"

[repositories."acme/web".kinds.fix.agents]
model = "opus"

[[selectors]]
match = { repository = "acme/web" }
stream = "work"

[[selectors]]
match = { kind = "fix" }
label = "operation"
```

### 9. Who writes and reads these keys

In this repository: the reader, the Nix module, the pages, and the test drives under `crates/flume/tests/profiles/live` and `tools`, all changed here.

In the others, read at crew `2268edff` and Boomdrive `ae5227a35`; each changes in its own work:

| File | Lines | What it must write |
|---|---|---|
| crew `nix/modules/runner/drives.nix` | 57 | `max_agents = lib.mkDefault stream.agents;` |
| the same | 73 to 80, 116 | in place of `repos`, `selectors`: for each address that a drive keeps, `{ match.repository = "<owner>/<name>"; stream = "<stream>"; }` |
| the same | 11, 17 and 73 | the comments that name `repos` |
| crew `nix/modules/runner/options.nix` | 99 | the description's `agents` of Flume's, as `max_agents`. crew's own option, `stream.agents`, is not Flume's key |
| crew `nix/tests/runner-drives.nix` | 47, 54, 56 and 134 | the keys that it reads and sets under `services.flume.settings` |
| Boomdrive `crates/boomdrive/tests/family.rs` | 50, 55 | `max_agents` |
| Boomdrive `design/the-flakes-configuration/host.nix` | 13, 60, 73 | `max_agents` and a selector |
| Boomdrive `design/the-flakes-configuration/design.md` | 37, 43 | the same, in its words |

A stream or label that crew's module gives is a value by key, so a computer's own value wins over it by `mkDefault`. `selectors` is a list, and a computer's own selector of the same `match` is a second one, which Flume refuses. crew's chore decides how a computer overrides one.

Boomdrive's Nix modules write only keys that stay: `host.multiplexer`, `terminal_app`, `inbox`, `sources`, `fetcher`, `clones`, `main_checkouts`, `agents.drive_variables`, `telemetry` and `set`. No writer was found in sluice, timber, weir, boom, millpond, headwater or rollway.

### 10. The order

`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format` has Flume read the new form alone, so the file and the program change in one step on each computer:

1. This lands, and one release of Flume carries `[[selectors]]` and this change. No computer takes it by itself.
2. Boomdrive's set takes that release, with `family.rs`. A set that names it changes no computer until the computer's own configuration takes the set.
3. crew's chore lands and is released, needing that Flume or later.
4. Each computer's configuration takes the set and crew's release, and writes its own settings in the new form, in one commit and one switch. Its check reads the rendered file with the Flume that the set names, before the switch. A rollback takes the three back together.

What goes wrong out of order: an old Flume on a new file passes over `[host] max_agents`, so the computer has no bound, and refuses a stream's `max_agents`. A new Flume on an old file refuses every command, and names every key to change. Agents already at work go on, and nothing starts until the file is mended.

### 11. What the builder checks again

Found at Flume's main `bd768dfbb`, which this place took in:

- `room.rs` and `held.rs` read each place's document once and share it. The three refusals of decision 4 stand in `room.rs` as described.
- `config.rs` reads the keys of the table in decision 1, and no other.
- weir's main has no reader of a length of time (decision 5).
- No place's document and no pinned schema holds the `unknown` of decision 4: only the host's facts, which are read from the settings at each ask. A document that holds the word still reads.
- crew and Boomdrive are at the revisions that decision 9 was read at, and neither writes `[host] terminal`.

Still to check, before the chores of decision 10 start:

- The lines in decision 9.
- That nix-darwin and NixOS link the new file and restart `flume host` in one activation. The reader opens the file at each command and each start, so a refusal between the two steps passes on the next read.

## Risks / Trade-offs

- [One misspelled key stops every command on a computer] → The refusal names the key and the closest one. Flume's Nix module passes an undeclared key, so a computer's own check should read the rendered file with Flume before a switch.
- [An older Flume refuses a key of a newer one] → The accepted rule wants it. A file and its Flume are pinned together.
- [A key is missing from the tree, and a good file is refused] → A test reads `every-key.toml`, which sets every key of the module, through the pass.
