# Spec Delta

## MODIFIED Requirements

### Requirement: The host gives a repository's own settings for every kind

The host's `[repositories."<repository>".agents]` SHALL give own settings to
every agent of every kind in that repository, read as it stands at
each start, within the `host-repository` layer beneath
`[repositories."<repository>".kinds.<kind>.agents]` (32, 195, C.7).

#### Scenario: The host's word for every kind of a repository

- **WHEN** the host's `[repositories."/r".agents.programs.agent.settings]` gives `line = "repo"` and its `[kinds.fix.agents.programs.agent.settings]` gives `line = "kind"`
- **THEN** a fix and a chore in `/r` are given `line = "repo"` from `host-repository`, and a fix in `/s` `line = "kind"` from `host-kind` (S102, 32, 195)

#### Scenario: The host's word for one kind of a repository before every kind

- **WHEN** the host's `[repositories."/r".kinds.fix.agents.programs.agent.settings]` gives `line = "fix"` and its `[repositories."/r".agents.programs.agent.settings]` gives `line = "repo"`
- **THEN** a fix in `/r` is given `line = "fix"` and a chore in `/r` `line = "repo"`, each from `host-repository` (32)
