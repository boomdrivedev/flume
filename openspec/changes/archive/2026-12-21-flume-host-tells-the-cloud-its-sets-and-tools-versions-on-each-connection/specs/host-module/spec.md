## ADDED Requirements

### Requirement: settings declares the set table

`services.flume.settings` SHALL declare `set`: `version`, a version, and `tools`, each tool by its name with a version, each version a string of 1 to 64 characters of a digit and then letters, digits, `.`, `+`, `_` and `-`, as flume reads `[set]`. A version of another form SHALL fail evaluation, naming its option, and a set table SHALL render as `[set]` and `[set.tools]` (`flume-reads-the-sets-versions-from-its-managed-layers-set-table`).

#### Scenario: A version that flume does not read

- **WHEN** `nix:test` evaluates the options with `settings.set.version = "v0.55.4"`, and again with `settings.set.tools.sluice = "latest"`
- **THEN** each evaluation fails, naming `services.flume.settings.set.version` and `services.flume.settings.set.tools.sluice`

#### Scenario: A set rendered and read

- **WHEN** `nix:test` renders `nix/tests/every-key.nix`, whose `settings` gives `set.version = "0.55.4"` and `set.tools` naming `sluice` at `0.125.0` and `boom` at `0.38.0`, and `the_modules_files_read_whole` reads the file it renders
- **THEN** the file holds `[set]` with `version = "0.55.4"` and `[set.tools]` with `boom = "0.38.0"` and `sluice = "0.125.0"`, and flume's reader of the host's configuration reads the set from it with no fault
