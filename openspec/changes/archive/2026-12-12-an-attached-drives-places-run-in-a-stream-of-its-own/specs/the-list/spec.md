## ADDED Requirements

### Requirement: The list gives a line for each attached drive's stream

The core SHALL give a line for each attached drive's own stream, as it
gives one for each stream the host declares, in status's order and in
the same form (`an-attached-drives-places-run-in-a-stream-of-the-drives-own`).

#### Scenario: An attached drive's stream

- **WHEN** the engine scenario `an_attached_drives_stream_in_the_list` attaches the fake host to `drv-a`, named `vpp`, declares no stream, and scripts the fake terminal to read `vpp` running
- **THEN** the list gives `vpp · session vpp · runs` beside the line of `default` (107, 143)
