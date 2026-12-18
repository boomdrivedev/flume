## ADDED Requirements

### Requirement: clone gives the host's clone of a repository

`flume clone <owner/name>` SHALL ask the core for the host's clone of the repository at that address, and answer in the JSON form `clone`: `repository`, `folder`, `fetched` and `copies`, each written, `null` where it is none. It SHALL exit 0 whether or not the host keeps a clone, and SHALL need no repository to run in (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).

#### Scenario: The clone through the command line and the core

- **WHEN** the command-line test `the_clone_through_the_command_line_and_the_core` names a scratch root of clones in the host's managed layer, holding a bare clone of a scratch remote at `acme/atlas/atlas.git`, and runs `flume clone acme/atlas --json` outside any repository
- **THEN** it exits 0, its answer is the core's own read of the clone of `acme/atlas` over the same state, and its `folder` is `<root>/acme/atlas`

#### Scenario: A repository the host keeps no clone of

- **WHEN** the same test runs `flume clone acme/gone --json`
- **THEN** it exits 0 with `{"clone": {"repository": "acme/gone", "folder": null, "fetched": null, "copies": null}}`

### Requirement: clone prints the folder and each copy for a person

`flume clone` with no `--json` SHALL print `<owner/name>: <folder>`, then each copy's line as status prints it, indented by two spaces; or `<owner/name>: no clone on this host` where the host keeps none.

#### Scenario: The person's form

- **WHEN** the unit test `a_clone_is_printed_with_its_copies` prints the clone of `acme/atlas` at `/clones/acme/atlas`, whose copy of `origin` began at `2026-12-12T10:00:00Z` and is 180 seconds old, and then the clone of `acme/gone`, which the host keeps none of
- **THEN** the first prints `acme/atlas: /clones/acme/atlas` and `  copy of origin: fetched 3m ago, at 2026-12-12T10:00:00Z`, and the second prints `acme/gone: no clone on this host`

### Requirement: clone's help says that it fetches nothing

`flume clone --help` SHALL say that the command gives the folder of the host's clone of the repository at the address, and when that clone was last fetched, read from the clone and the fetcher's record, and that it fetches nothing.

#### Scenario: The clone's help

- **WHEN** the command-line test `each_commands_help_says_its_words` runs `flume clone --help`
- **THEN** it names `<REPOSITORY>`, says the command gives the folder of the host's clone of the repository and when it was last fetched, and says it fetches nothing
