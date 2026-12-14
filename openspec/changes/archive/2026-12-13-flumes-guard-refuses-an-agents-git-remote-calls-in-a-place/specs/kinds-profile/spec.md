## ADDED Requirements

### Requirement: flume's own kinds tell no agent to call a remote

No declaration or prompt of flume's own kinds, at any version, SHALL name `git fetch`, `git pull`, `git ls-remote` or `git remote update`. A conflict's fix merges the revision the merge queue names, which the host's clone holds, and needs no fetch (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: Every own kind read

- **WHEN** the unit test `no_own_kind_tells_an_agent_to_call_a_remote` reads the declaration and each prompt of every version of flume's own fix, chore and change
- **THEN** none names `git fetch`, `git pull`, `git ls-remote` or `git remote update`
