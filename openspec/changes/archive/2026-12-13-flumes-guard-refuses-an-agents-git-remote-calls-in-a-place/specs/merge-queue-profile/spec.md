## ADDED Requirements

### Requirement: sluice's refresh is `sluice refresh`

The sluice profile SHALL give a place's refresh as `sluice refresh`, the command that has sluice host, the host's one fetcher of the repository, bring each remote's copy up, run in the place's worktree. It SHALL form it as text, asking sluice host nothing and running no `sluice` command (`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch`, `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: A place's refresh

- **WHEN** the unit test `a_places_refresh_is_sluice_refresh` asks the profile for the refresh of a place on `bolt/a-piece` over a stand-in sluice host that logs every ask
- **THEN** the answer is `sluice refresh`, the stand-in logged no ask, and no `sluice` command ran
