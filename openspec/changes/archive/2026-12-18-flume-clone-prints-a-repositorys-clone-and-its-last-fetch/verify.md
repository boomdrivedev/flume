# Verify

The change `flume-clone-prints-a-repositorys-clone-and-its-last-fetch`, verified on `change/flume-clone-prints-a-repositorys-clone-and-its-last-fetch` at `f92d3338e`, against its base `bolt/flume-prints-where-a-repositorys-clone-is` at `c4b9e37`, as the host's copy of `origin` held it at its fetch of 2026-12-18T21:13:03Z.

The work holds. The checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of its two delta specs.

## The checks

`sluice exec bolt/flume-prints-where-a-repositorys-clone-is`, run once with no command after it, exited 0: `passed: 11 tasks`, its results recorded under their keys for `f92d333`.

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:fence` | passed, its 8 cases |
| `root:format` | passed |
| `core:format`, `core:lint` | passed |
| `conformance:format`, `conformance:lint`, `conformance:calls` | passed |
| `flume:format`, `flume:lint` | passed |
| `flume:calls` | passed, 6 tests, `the_clone_and_its_copies_are_read_with_no_call` among them |

## OpenSpec

- `openspec instructions apply --change flume-clone-prints-a-repositorys-clone-and-its-last-fetch --json` gives the state `all_done`, 9 tasks of 9 complete, none remaining.
- `openspec validate flume-clone-prints-a-repositorys-clone-and-its-last-fetch --strict` gives `Change 'flume-clone-prints-a-repositorys-clone-and-its-last-fetch' is valid`.

## The specs against the work

### `host-clones`

| requirement | scenario | where the work meets it |
|---|---|---|
| The core reads the host's clone of a repository and its last fetch | A clone fetched from two remotes | `Engine::clone_of` (`crates/flume-core/src/clones.rs`) reads `host.clone_of`, then `fetcher_copies` of the folder at the host's clock. `last_fetched` takes the newest `began`, compared by `rfc3339_read`. The engine scenario `the_clone_gives_its_folder_and_its_last_fetch` asserts the folder, `fetched` `2026-12-12T10:00:00Z`, and the ages 180 and 3,780, and the answer's JSON. |
| | A clone never fetched | The same scenario's second case: `origin` with no fetch answered and the refusal `could not read from remote` gives no `fetched` and the copy with no age and the refusal's words. |
| | Copies that could not be read | The same scenario's third case: `CopiesRead::CouldNotRead` gives no `fetched` and `CopiesStatus::CouldNotRead` with the record's words. |
| A repository the host keeps no clone of reads as none | No clone | `a_repository_with_no_clone_reads_as_none` asserts the answer with every field none, exit 0, the JSON with each field written as `null`, and an empty fetcher log. An address that is not one owner and one name gets no folder from `location` (`crates/flume/src/host/clones.rs`), whose own test reads `acme/..` as none. The core adds no check of the address. |
| A read of the clone fetches nothing | Many reads over the fakes | `a_read_of_the_clone_asks_no_head` asserts 100 asks, each `copies /clones/acme/atlas`, and no `head` and no `record_default_branch`. |
| | Many reads over real git | `the_clone_and_its_copies_are_read_with_no_call` (`crates/flume/tests/profiles/calls/main.rs`) reads `flume::host::clones::clone_of` and the git fetcher's `copies` 100 times each. Each read gives the folder, and the count of calls to `origin` stays 0. It passed in the gate's `flume:calls`. |

The three engine scenarios are listed in `engine/mod.rs` and cite the statement's clauses 60 and 61.

### `command-line`

| requirement | scenario | where the work meets it |
|---|---|---|
| clone gives the host's clone of a repository | The clone through the command line and the core | `Command::Clone` (`crates/flume/src/commands/mod.rs`) answers with the core's `clone_of`, built as every other command builds the core. `the_clone_through_the_command_line_and_the_core` (`crates/flume/tests/commands.rs`) runs `flume clone acme/atlas --json` from the scratch root, outside any repository. It asserts exit 0, the answer equal to `core_over`'s `clone_of("acme/atlas")`, and `folder` `<root>/acme/atlas`. |
| | A repository the host keeps no clone of | The same test runs `flume clone acme/gone --json` and asserts exit 0 and the JSON the scenario gives. |
| clone prints the folder and each copy for a person | The person's form | `person` (`crates/flume/src/commands/print.rs`) prints `<repository>: <folder>` and `copies_lines` at two spaces, or `<repository>: no clone on this host`. `a_clone_is_printed_with_its_copies` asserts both forms as the scenario gives them. |
| clone's help says that it fetches nothing | The clone's help | The command's doc comment gives its help. `each_commands_help_says_its_words` (`crates/flume/tests/command_line.rs`) asserts `<REPOSITORY>`, the folder of the host's clone at `<owner>/<name>`, when it was last fetched from the clone and the fetcher's record, and `It fetches nothing`. The help names no tool. |

The value's id is `address`, so it does not collide with the global `--repository` argument. Its value name stays `<REPOSITORY>`, as the spec gives it.

## The rest of the tasks

- 3.1: `site/src/content/docs/reference/commands.md` has the command's row, `flume clone` among the commands that only read, and the section `## flume clone`, which covers its JSON form, its examples, the answer for no clone and that it fetches nothing. The page names no tool. `configuration.md`'s `clones` row links to the section.
- 3.3: `boom show a-tool-finds-the-hosts-clone-of-a-repository-through-flume-clone` gives the invariant proposed at `0d9d7b279b9e`, no version accepted. It binds the whole system and its sources are `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository` and `a-rule-two-tools-apply-has-one-owner`. It stays proposed until the person accepts it in Boom.

## Not covered by the specs

Where the engine was built with no fetcher, `fetcher_copies` gives none. The answer then has a `folder` with `copies` and `fetched` both `null`. No requirement names this case. Status reads copies through the same `fetcher_copies` and gives the same answer. An unknown `[host] fetcher` refuses every command that builds the core before the read. This is a note, not a fault.
