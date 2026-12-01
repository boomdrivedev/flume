## MODIFIED Requirements

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold an event for each request of a place, `EffectBegun` and `EffectFailed`, an event for each side effect's outcome, and an event for each reading of the world, each naming `fw.host.report` and requiring `place`, `lease` and `at`. It SHALL hold none of `PlaceLaunched`, `PlacePhaseChanged`, `StageChanged`, `QuestionAsked` or `QuestionAnswered` (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each event of a place that design.md names is there, each names `fw.host.report` and requires `place`, `lease` and `at`, and none of the five events that the compare step made is there

### Requirement: No event carries a path or a repository's content

No event of the schema SHALL carry a path on the host, a file of a repository, a prompt, an agent's settings or a terminal's bytes. An event SHALL name such content as a material, by its SHA-256 alone. A repository SHALL be named by its `owner/name`, or by its id where it has none, and a location by its digest (`a-tools-store-holds-no-repository-content`).

#### Scenario: A repository by its name

- **WHEN** an instance of `LaunchAsked` names its repository `/Users/a/atlas` and is checked against its JSON Schema
- **THEN** the schema refuses it, and `madswan/atlas` is taken

#### Scenario: A material by its digest

- **WHEN** an instance of `LaunchAsked` names its material by 64 hexadecimal digits, and another names it by a path
- **THEN** the schema takes the first and refuses the second

## ADDED Requirements

### Requirement: Version 1 holds a host's decline of a launch

Version 1 SHALL hold `LaunchDeclined`, naming `fw.host.report`, beside `LaunchOffered` and `LeaseTaken`: the launch, the lease's number, the host by the id that `LeaseTaken` names, the first thing the host lacks, its repository, the kind's version or what the repository declares to make ready, each with its name, and when (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A decline and its permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `LaunchDeclined` names `fw.host.report` and requires `launch`, `lease`, `host`, `lacks` and `at`

#### Scenario: A decline names what its host lacks

- **WHEN** instances of `LaunchDeclined` are checked against its JSON Schema, one for each of `repository`, `kind-version` and `readiness`, and others naming `room`, a lack with no name, and no host
- **THEN** the three pass and the others fail
