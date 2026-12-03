## MODIFIED Requirements

### Requirement: Version 1 holds the host's capacity alone

Version 1 SHALL hold one message, `Capacity`, which SHALL name the permission `boomdrive.host.report` and require the host's `running`, `bound` and `room`, and `streams`. Each stream SHALL require its `name`, `priority`, `running`, `bound` and `room`.

#### Scenario: The capacity and its permission

- **WHEN** the test `version_one_holds_the_capacity_alone` reads version 1 through `weir_schema`
- **THEN** version 1 holds `v1.Capacity` and no other message, it names `boomdrive.host.report`, it requires `running`, `bound`, `room` and `streams`, and each stream requires `name`, `priority`, `running`, `bound` and `room`
