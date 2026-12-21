## ADDED Requirements

### Requirement: The host's inbox is one seam that names no tool

There SHALL be one interface for the host's inbox, beside the seams that "One interface per seam" names, offering the one operation that "The inbox seam keeps a drive's follows as its sources" names and no operation of the core's. No interface SHALL name a tool, and `millpond` and `headwater` SHALL be found as words in no source outside a `profiles` directory (`code-outside-a-profile-names-no-tool`).

#### Scenario: No inbox's tool named outside a profile

- **WHEN** the test `no_tool_is_named_outside_a_profile` in `crates/flume-conformance/tests/no_tool.rs` searches the seams', core's, fakes', suite's and commands' sources for `millpond` and `headwater` as words, beside the words it searches for already
- **THEN** none is found outside a `profiles` directory

### Requirement: The inbox seam keeps a drive's follows as its sources

The inbox seam SHALL take a drive and its whole set of follows that stand, each with its id, its channel and each repository it reads with its packages, and SHALL make the drive's sources name each follow and no other. It SHALL answer `Recorded` where it recorded the drive's settings anew, `Alike` where they already named the set, and a refusal naming why, recording nothing then.

#### Scenario: The inbox's scenarios over the fake

- **WHEN** the inbox seam's scenarios run against the fake inbox: a drive's first follow, the same set again, a second follow, a follow that ends, the last follow ending, and a refusal the fake scripts
- **THEN** the answers are `Recorded`, `Alike`, `Recorded`, `Recorded`, `Recorded` and the refusal's words, and the fake's log gives each ask with its drive and its follows in order

### Requirement: The types of a follow

The seams SHALL pass a follow as its id, its channel and its repositories in order, a followed repository as its `<owner>/<name>` and its packages in order, and the inbox's answer as `Recorded` or `Alike`. None SHALL name a tool.

#### Scenario: A follow carried whole

- **WHEN** the unit test `a_follow_is_carried_whole` in `crates/flume-seams` makes a follow on `stable` reading `madswan/web` with `pkg:github/madswan/web`, serializes it and reads it back
- **THEN** it reads back equal, its repositories and packages in their order
