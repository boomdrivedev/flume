## ADDED Requirements

### Requirement: Version 5's versions and tools take their forms

In `v5.Versions`, `set` SHALL be a version or null, and `tools` SHALL hold 1 to 64 tools, each with a `name` of 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and a `version`. A version SHALL be 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. The message and each tool SHALL hold no field they do not name (`flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions`).

#### Scenario: Versions that read

- **WHEN** the test `version_fives_versions_and_tools_take_their_forms` checks `v5.Versions` whose `set` is `0.55.4`, null, `0.56.0-beta.1+build.7` and a version of 64 characters, each with the one tool `flume` at `0.51.4`, one whose tool's version is `0-unstable-2026-12-01`, one naming `claude-code`, and one naming 64 tools
- **THEN** the check takes each

#### Scenario: Versions that do not read

- **WHEN** the same test checks `v5.Versions` whose `set` is `v0.55.4`, the empty string or a version of 65 characters, one whose tool's version is `latest`, one naming no tool, 65 tools, or a tool `Sluice`, `-flume` or `flume host`, one holding `host` beside its own fields, and one whose tool holds `path`
- **THEN** the check refuses each, naming `v5.Versions` and the place

## MODIFIED Requirements

### Requirement: Versions 5 and 6 are the pinned copy's

Version 5 SHALL hold one message, `Versions`, which names `boomdrive.host.report` and requires `set` and `tools`. Version 6 SHALL hold one message, `DriveFollows`, which names `boomdrive.account.write` and requires `drive` and `follows`. flume host SHALL send `v5.Versions` only where host-socket says, and no message of version 6. Versions 1 to 4 SHALL be as before, byte for byte (`a-released-schema-version-only-grows`).

#### Scenario: The two versions and their permissions

- **WHEN** the test `versions_five_and_six_are_the_pinned_copys` reads versions 5 and 6 through `weir_schema` in a store's form
- **THEN** version 5 holds `v5.Versions` alone, naming `boomdrive.host.report` and requiring `set` and `tools`, and version 6 holds `v6.DriveFollows` alone, naming `boomdrive.account.write` and requiring `drive` and `follows`

#### Scenario: Versions 1 to 4 as they were

- **WHEN** the tests `version_one_holds_the_capacity_alone`, `version_two_holds_the_drives_and_the_repositories`, `version_three_holds_the_drives_repositories` and `version_four_holds_the_capacity_and_the_spoken_versions` read versions 1 to 4 of the pinned copy
- **THEN** each holds the messages it held before, as before
