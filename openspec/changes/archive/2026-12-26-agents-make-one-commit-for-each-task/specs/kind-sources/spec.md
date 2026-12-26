# Spec Delta

## MODIFIED Requirements

### Requirement: A source's fault refuses only the launches naming it

A source's file that is not TOML, gives no `kinds_dir`, gives one
neither absolute nor under `~`, gives a key flume does not know, or is
named `flume`, `repo`, `launch` or a name no identity allows, SHALL
refuse each launch naming its source, naming the file and the fault, and
no other launch; a `kinds_dir` that does not exist SHALL refuse such a
launch naming the directory (4, 154, 159, 191).

#### Scenario: A file with no kinds_dir

- **WHEN** the sources directory holds `bad.toml` with no `kinds_dir`, and launches name `bad/x@1`, `fix` and `acme/review@1`, acme's review@1 locked by the host
- **THEN** the first is refused naming `bad.toml` and `kinds_dir`, and makes nothing, and the other two are made (S96, 4, 159, 191)

#### Scenario: A file taking flume's own source's name

- **WHEN** the sources directory holds `flume.toml` giving a `kinds_dir` that holds `change@15`, and a launch names `flume/change@2`
- **THEN** the launch runs flume's own change@2, and a launch of `flume/change@15` is refused naming the versions flume holds (154)

#### Scenario: A kinds_dir not yet written

- **WHEN** `acme.toml` names a `kinds_dir` that does not exist, and a launch names `acme/review@1`
- **THEN** it is refused naming the directory as missing, and makes nothing (4, 159, 191)
