# Spec Delta

## ADDED Requirements

### Requirement: A paused stream starts no agent of its drive's places

While a stream is paused for a drive, no agent of that drive's places in the stream SHALL start: a stage due to start SHALL wait for room, naming the stream and the control that paused it, read as waiting on the host and never on its caller. The wait SHALL hold none of the host's or the stream's room. Agents running SHALL run on. Once the stream is resumed, the stage SHALL start as room allows.

#### Scenario: A paused stream on a host with room

- **WHEN** a live control pauses `work` for `local` over the fakes, on a host with room, and a fix of `local` is launched in `work`
- **THEN** its code stage waits for room, its want naming `work` and the control, status reads it waiting on the host, and a fix of an attached drive launched in `work` starts its code stage

#### Scenario: Resumed

- **WHEN** a live control then resumes `work`, and the host settles
- **THEN** the fix's code stage starts
