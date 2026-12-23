## ADDED Requirements

### Requirement: A report that lies outside the place's own folder is refused

A launch SHALL be refused whole, naming the kind, the stage and the path, and SHALL leave nothing made, when a stage of its kind, simple or statechart, delivers `report:<path>` whose path does not lie in the place's own folder: one that does not begin `{{state}}/`, or whose rest is empty, absolute or holds a `..` part. A report lies where no gate reads it (4, 24, 128; `a-steps-report-is-written-where-no-gate-reads`).

#### Scenario: A report inside the place

- **WHEN** a repository's simple kind `notes` has its stage `write` deliver `report:notes.md`, and a launch names `notes`
- **THEN** it is refused naming the kind, the stage `write`, `notes.md` and `{{state}}`, and the fakes record no make and no held state (4, 24)

#### Scenario: A statechart stage's report inside the place

- **WHEN** a statechart kind's stage-template state `main.work` delivers `report:out/notes.md`, and a launch names the kind
- **THEN** it is refused naming the state and `out/notes.md`, and nothing is made (4, 24, 175)

#### Scenario: A report that leaves the place's own folder

- **WHEN** one launch's kind has its stage deliver `report:{{state}}/../notes.md`, and another's `report:{{state}}`
- **THEN** each launch is refused naming its stage and its path, and nothing is made (4, 24, 128)

#### Scenario: A committed report inside the place

- **WHEN** a repository's simple kind has its stage deliver `committed:notes.md`, and a launch names it
- **THEN** the place is made and its stage begins (24)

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

- **WHEN** a launch names `change@13`
- **THEN** it is refused naming change@13 and the versions held, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 and 12, and nothing is made (4)

#### Scenario: A version the repository's declaration does not hold

- **WHEN** a repository declares `change` at version 1 and a launch names `change@2`
- **THEN** the launch is refused naming the version, since the repository's declaration resolves the name, and nothing is made (4, 19, 154)

#### Scenario: A kind of a host's source named whole

- **WHEN** the host's source acme holds `review@2`, locked by the host, and a launch names `acme/review@2`
- **THEN** the place runs acme's review@2, and status names `acme/review@2` (154, 155)
