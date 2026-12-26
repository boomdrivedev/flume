# Spec Delta

## MODIFIED Requirements

### Requirement: A launch may name its kind's version

A launch's kind SHALL be a name, a name and a version, or an identity,
`<source>/<name>` with or without `@<version>`, resolved as the
kind-sources capability says: a name over the launch's declaration, the
repository's and flume's own, and a version the one named, else the
newest the locks record, else the newest its source holds; a version its
source does not hold SHALL refuse the launch naming it and the versions
held, and leave nothing made (4, 19, 22, 154).

#### Scenario: No version named

- **WHEN** a repository that declares no `change` and locks nothing launches `change`
- **THEN** the place runs change@14, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@14` (22, 154, 162)

#### Scenario: change@13 named

- **WHEN** the same repository launches `change@13`
- **THEN** the place runs change@13, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@13` (22, 154, 162)

#### Scenario: change@12 named

- **WHEN** the same repository launches `change@12`
- **THEN** the place runs change@12, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@12` (22, 154, 162)

#### Scenario: change@11 named

- **WHEN** the same repository launches `change@11`
- **THEN** the place runs change@11, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@11` (22, 154, 162)

#### Scenario: change@10 named

- **WHEN** the same repository launches `change@10`
- **THEN** the place runs change@10, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@10` (22, 154, 162)

#### Scenario: change@9 named

- **WHEN** the same repository launches `change@9`
- **THEN** the place runs change@9, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@9` (22, 154, 162)

#### Scenario: change@8 named

- **WHEN** the same repository launches `change@8`
- **THEN** the place runs change@8, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@8` (22, 154, 162)

#### Scenario: change@6 named

- **WHEN** the same repository launches `change@6`
- **THEN** the place runs change@6, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@6` (22, 154, 162)

#### Scenario: change@5 named

- **WHEN** the same repository launches `change@5`
- **THEN** the place runs change@5, its first stage construct, its code stage one agent for the whole change and its agents in `full` from its kind, and status names `flume/change@5` (22, 154, 162)

#### Scenario: change@3 named

- **WHEN** the same repository launches `change@3`
- **THEN** the place runs change@3, its code stage one agent for the whole change, and status names `flume/change@3` (22, 154, S119)

#### Scenario: change@2 named

- **WHEN** the same repository launches `change@2`
- **THEN** the place runs change@2, its code stage repeating per task group, and status names `flume/change@2` (22, 154)

#### Scenario: change@1 named

- **WHEN** the same repository launches `change@1`
- **THEN** the place runs change@1, its code stage one agent for the whole change, and status names `flume/change@1` (22, 154)

#### Scenario: A version flume does not hold

- **WHEN** a launch names `change@15`
- **THEN** it is refused naming change@15 and the versions held, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13 and 14, and nothing is made (4)

#### Scenario: A version the repository's declaration does not hold

- **WHEN** a repository declares `change` at version 1 and a launch names `change@2`
- **THEN** the launch is refused naming the version, since the repository's declaration resolves the name, and nothing is made (4, 19, 154)

#### Scenario: A kind of a host's source named whole

- **WHEN** the host's source acme holds `review@2`, locked by the host, and a launch names `acme/review@2`
- **THEN** the place runs acme's review@2, and status names `acme/review@2` (154, 155)
