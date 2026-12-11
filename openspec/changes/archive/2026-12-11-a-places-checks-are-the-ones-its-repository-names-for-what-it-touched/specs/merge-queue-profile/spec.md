## ADDED Requirements

### Requirement: sluice's checks are `sluice exec <base>`

The sluice profile SHALL give a place's checks as `sluice exec <base>`,
the place's base as its one argument and no command after it, which
runs under sluice's bound the checks the base's policy requires for the
projects the worktree's head affects. It SHALL form the command with no
`sluice` command run and no ask of sluice host
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`).

#### Scenario: A place on a bolt

- **WHEN** the profile gives the checks of a place whose base is `bolt/a-piece`, through a stand-in sluice host that logs every ask
- **THEN** the answer is `sluice exec bolt/a-piece`, with nothing after it, the stand-in logged no ask, and no `sluice` command ran
