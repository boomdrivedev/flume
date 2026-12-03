## MODIFIED Requirements

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlacePhaseChanged`, `PlaceRemoved`, `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded`, each naming the permission `boomdrive.host.report`. Each SHALL carry `place`, a place's id of 32 hexadecimal digits, and `lease`, a launch's id with a lease's number of at least 1, or null.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the seven events is there, each names `boomdrive.host.report`, and each requires `place` and `lease`

### Requirement: Version 1 holds a launch's offer and lease and a live control

Version 1 SHALL hold `LaunchOffered`, naming `boomdrive.launch.offer`, with the launch's id, the lease's number and its expiry; `LeaseTaken`, naming `boomdrive.host.report`, with the launch, the lease's number and the place; `LiveControlAsked`, naming `boomdrive.hosts.manage`; and `LiveControlAnswered`, naming `boomdrive.host.report`.

#### Scenario: The other events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `LaunchOffered` names `boomdrive.launch.offer` and requires `launch`, `lease` and `expires_at`; `LeaseTaken` names `boomdrive.host.report`; `LiveControlAsked` names `boomdrive.hosts.manage`; and `LiveControlAnswered` names `boomdrive.host.report`
