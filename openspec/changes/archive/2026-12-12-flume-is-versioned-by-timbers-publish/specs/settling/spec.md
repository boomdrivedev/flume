## ADDED Requirements

### Requirement: flume host's answer to a hello names its version, revision and build

flume host's answer to a client's hello SHALL give `version`, the
version of its package or empty where it has none, and `revision` and
`build`, as `flume --version` names them, beside `protocol`, `pid` and
`since` (residents-speak-json-lines-over-a-unix-socket;
`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: The answer to a hello

- **WHEN** a client says its hello to flume host's socket, served in the kit
- **THEN** flume host answers one line holding `version`, the version of its package or empty where it has none, `revision`, `build`, `protocol`, `pid` and `since` (`flume_hosts_answer_names_its_version_revision_and_build` in `crates/flume/src/served.rs`)
