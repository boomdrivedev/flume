# Verify

The verify stage of `flumes-guard-reads-whether-a-host-runs-sluice-from-its-fetcher`, on `change/flumes-guard-reads-whether-a-host-runs-sluice-from-its-fetcher` at `b694ec7`, against its base `bolt/flumes-guard-reads-the-hosts-fetcher` at `685dc02`.

The work holds. The checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of the change's specs.

## The checks

`sluice exec bolt/flumes-guard-reads-the-hosts-fetcher`, run once with no command after it, read the base at `685dc02` from this host's copy. It ran the checks for what the branch's head touched and passed all 27 tasks. It recorded their results under their keys for `b694ec7`.

| project | tasks |
|---|---|
| `conformance` | `calls`, `format`, `lint` |
| `core` | `format`, `lint` |
| `events` | `format`, `lint`, `schema-generated` |
| `fakes` | `format`, `lint` |
| `flume` | `calls`, `format`, `lint` |
| `host-socket` | `format`, `lint` |
| `models` | `typecheck` |
| `nix` | `format`, `lint`, `typecheck` |
| `plugin-claude` | `format`, `typecheck` |
| `plugin-herdr` | `lint` |
| `root` | `fence`, `format`, `lint` |
| `seams` | `format`, `lint` |

The gate runs one kind of test, the count of the calls to a remote under load. `flume:calls` passed its 5 tests and `conformance:calls` passed too. The gate does not run the tests that the tasks name. The apply stage ticked each task only after its own check passed, and this stage ran no wider suite.

## OpenSpec

- `openspec instructions apply --change flumes-guard-reads-whether-a-host-runs-sluice-from-its-fetcher --json`: state `all_done`, 9 of 9 tasks complete, 0 remaining.
- `openspec validate flumes-guard-reads-whether-a-host-runs-sluice-from-its-fetcher --strict`: "Change 'flumes-guard-reads-whether-a-host-runs-sluice-from-its-fetcher' is valid".

## The specs against the work

### seam-contracts

- **The fetcher's refresh (added).** `Fetcher::refresh(&self) -> Option<String>` in `crates/flume-seams/src/fetcher.rs` is a required part with no default. Its comment says that it is the command, that forming it asks nothing and runs nothing, and that it is none where flume fetches for itself.
  - "The fake fetcher's refresh": `the_fake_fetcher_gives_its_refresh_unless_flume_fetches_for_itself` in `crates/flume-fakes/tests/fakes.rs` reads `fetcher-refresh`. After `fetch_for_itself` it reads none, and the fake's log holds no call.
- **The merge queue's refresh (modified).** The comment of `MergeQueue::refresh` in `crates/flume-seams/src/merge_queue.rs` says that it is the command a refusal quotes and that it never says whether flume fetches for itself. The default stays none.
  - "A profile that names no refresh": `a_merge_queue_names_no_refresh_unless_its_profile_does` reads none, with the message "its profile names none".

### fetcher-profile

- **Each fetcher says whether flume fetches for itself (added).** `crates/flume/src/profiles/merge_queue/sluice/mod.rs` holds `REFRESH = "sluice refresh"` once. `Sluice::refresh` and `SluiceFetcher::refresh` both give it, as text, with no ask and no `sluice` command. `GitFetcher::refresh` gives none.
  - "The refresh of each fetcher bound": `each_fetcher_says_whether_flume_fetches_for_itself` in `crates/flume/src/profiles.rs` binds each fetcher through `profiles::fetcher`, which `core_built` uses. It reads the binding from `HostConfig::layers` naming `sluice`, `git` and none. It reads `sluice refresh`, equal to the merge queue profile's refresh of a place, then none, then none.

### agent-profile

- **The guard refuses a call to a remote where the host's fetcher is sluice (renamed, modified).** `Engine::refresh` in `crates/flume-core/src/refresh.rs` reads in the order of design decision 4:
  1. the engine's host's fetcher: `CouldNotRead` with none, `NotKept` where it names no refresh, before any read of the place;
  2. the held place: where none stands, `Kept` with the fetcher's refresh and copies that could not be read, naming the place;
  3. the binding: where it names a bound merge queue that names a refresh, `Kept` with that refresh and the merge queue's copies; otherwise `Kept` with the fetcher's refresh and copies.

  `remote_refused` in `crates/flume/src/profiles/agent/claude/hook.rs` refuses only on `Kept` and records `<act>: <line>`.
  - "An agent fetches": `an_agent_tries_to_fetch` reads a refusal. Status lists `git fetch` under `refused_acts`, and the stage goes on.
  - "A merge queue that names no refresh": `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` sets `keep_no_copy`, reads a refusal, and reads `git fetch` among `refused_acts`.
  - "The core reads the host's fetcher": `the_core_answers_what_keeps_a_places_copy` reads, in order:
    - `Kept` with `queue-refresh` and the merge queue's copy aged 90;
    - for a place that does not stand, `Kept` with `fetcher-refresh` and copies that could not be read;
    - after `keep_no_copy`, `Kept` with `fetcher-refresh` and the fake fetcher's copy aged 60;
    - after `fetch_for_itself`, `NotKept`.
  - "Each call to a remote wherever a line runs it" and "A mention or a read of the copy is no call to a remote": this change did not touch `guard::remote_call` or its unit tests.
- **A refusal of a call to a remote names the refresh and the copy's age (modified).** `remote_reason` says "This host's fetcher alone calls the repository's remote, and only when an act needs it". It names the act, each copy through `copies_lines`, and the refresh.
  - "The refusal's words": `an_agent_tries_to_fetch` reads `` `git fetch` ``, the host's fetcher's words, `` `queue-refresh` ``, the absence of `fetcher-refresh`, and `copy of origin: fetched 2m ago, at <time>`.
  - "The host's fetcher's refresh": `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` reads `` `git fetch` ``, `` `fetcher-refresh` `` and `copy of origin: fetched 2m ago, at <time>`.
  - "Copies that could not be read": `a_refusal_names_copies_that_could_not_be_read` is unchanged. The fake fetcher's default refresh keeps it refusing, with `queue-refresh`.
- **A call to a remote goes where flume fetches for itself (renamed, modified).** `remote_refused` gives none where the core cannot be built (`build().ok()?`), and on `NotKept` and `CouldNotRead`, and records nothing then.
  - "A host whose fetcher is flume's own" and "A merge queue that keeps no copy": `a_fetch_goes_where_flume_fetches_for_itself` sets `fetch_for_itself`. It reads `git fetch origin main` allowed with empty `refused_acts`. After `keep_no_copy` it reads the same again.

### The rest of the tasks

- 3.1: the Claude Code guide's PreToolUse row and its paragraph on the guard name `[host] fetcher = "sluice"`, "whatever the place's merge queue", the merge queue's refresh where it names one, else the host's fetcher's, and that the call goes where flume fetches for itself. The `fetcher` row of `site/src/content/docs/reference/configuration.md` says that the guard reads the key too. It links `/flume/guides/claude-code/#what-each-hook-does`, a heading that exists.
- 4.1: `git grep -n flume-reads-each-acts-base-through-the-fetcher-its-host-names -- crates devenv.nix` prints nothing.

## The claims

The cited decision `flume-reads-whether-a-host-runs-sluice-from-one-fact@f088ee119fd2` and the invariant `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9` stand in Boom at the versions the proposal names. Boom no longer lists the withdrawn `flume-reads-each-acts-base-through-the-fetcher-its-host-names` for flume.

## Findings

None.
