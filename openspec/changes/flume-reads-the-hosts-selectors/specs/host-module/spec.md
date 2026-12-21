## ADDED Requirements

### Requirement: settings declares the host's selectors

`services.flume.settings` SHALL declare `selectors`, a list of tables,
each declaring `match`, a table of `repository` and `kind`, and `stream`
and `label`, each a string; flume judges the rest
(`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`).

#### Scenario: A selector's mistyped key

- **WHEN** `nix:test` evaluates the options with `settings.selectors = [ { match.kind = 3; stream = "work"; } ]`
- **THEN** evaluation fails naming `services.flume.settings.selectors` and `match.kind`

#### Scenario: A selector rendered

- **WHEN** `nix:test` renders `settings.selectors = [ { match = { repository = "acme/acme"; kind = "fix"; }; stream = "work"; } ]`
- **THEN** the file holds a `[[selectors]]` section with `stream = "work"`, then its `[selectors.match]` section with `kind = "fix"` and `repository = "acme/acme"`

## MODIFIED Requirements

### Requirement: Only the keys flume reads are declared

The module SHALL declare no key flume does not read at the revision it
is built from, so a stream's `points` and `pace` pass undeclared until
flume reads them (record 0025), and an account's `usage`, which flume
reads, is declared. It SHALL declare no word written before the current
one, so `host.terminal`, a label's `reserve` and `keep_free`, and a
`stream` or `label` in a kind's or a repository's table, which flume
refuses, pass undeclared (record 0055; record 0063).

#### Scenario: The declared keys

- **WHEN** `nix:test` reads the options `services.flume.settings` declares
- **THEN** `host` declares `multiplexer` and `ends_expire` and no `terminal`, a label declares `owed` and `reserved` and neither `reserve` nor `keep_free`, a stream declares neither `points` nor `pace`, an account declares `name`, `program`, `env`, `agents` and `usage`, a selector declares `match`, with `repository` and `kind`, `stream` and `label`, and a kind, a repository and a repository's kind declare no `stream` and no `label`
- **AND** `host.terminal`, which flume reads as `multiplexer` and refuses beside it, passes undeclared to be refused

#### Scenario: A kind's stream passes undeclared

- **WHEN** `nix:test` renders `settings` holding `kinds.fix.stream = "work"`
- **THEN** the file holds `[kinds.fix]` with `stream = "work"` as written, for flume to refuse naming its selector

### Requirement: Each table merges across modules

Each table of `settings` SHALL merge across the modules that set it, and
`selectors` SHALL hold every module's selectors, so values two modules
give are written into one file.

#### Scenario: Two modules' settings merge

- **WHEN** `nix:test` evaluates the options with one module setting `settings.selectors = [ { match.repository = "acme/acme"; stream = "work"; } ]` and `settings.streams.work.agents = 5`, and another setting `settings.selectors = [ { match.kind = "fix"; label = "operation"; } ]`
- **THEN** the file holds both selectors as `[[selectors]]` sections and `[streams.work]` with `agents = 5`

### Requirement: flume reads the rendered file whole

flume's own reader of the host's configuration SHALL read each file the
module renders with no fault, under the names the file gives each key
(C.7).

#### Scenario: flume reads the rendered files

- **WHEN** `the_modules_files_read_whole` in `flume:test` reads each file directly under `nix/tests/files` with `HostConfig`, passing over the folder `sources/`
- **THEN** each reads with no fault, and `every-key.toml` gives the streams, pools, accounts, selectors, kinds, labels, repositories and agents settings `every-key.nix` sets
