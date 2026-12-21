## MODIFIED Requirements

### Requirement: sluice forecasts a base place's branch

The sluice profile SHALL answer forecast by asking sluice host's socket
`forecast` of the base, the branch its head and the repository its
folder and worktree, starting no program: code 0 with `conflict` null
as clear, code 2 with `conflict` as in conflict, and any other answer,
or no sluice host on the socket, as could not read with its words. The
forecast SHALL submit nothing and leave no entry in sluice's records
(203, 210, C.6; sluice 64; core.6; `flumes-reads-start-no-git-process`).

#### Scenario: A base place's branch forecast over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a fix lands a change to `README.md` on `train/a`, and flume forecasts `train/a` onto `main`; then a change to `README.md` lands on `main` and flume forecasts again
- **THEN** the first forecast answers clear with `main`'s revision; the second answers in conflict on `README.md` with `main`'s new revision and no entry ahead; and `sluice status main --all --json` gives no submission of `train/a` after either (203, 210; sluice 64)

#### Scenario: A forecast starts no program

- **WHEN** the unit test `the_forecast_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice` gives the profile a `sluice` that is no program, and a stand-in sluice host on its socket answers a forecast in conflict on `README.md`, then the stand-in is gone and the profile forecasts again
- **THEN** the first forecast answers in conflict on `README.md` with the answer's head and base, the stand-in read the ask `forecast` naming the base, the branch as head and the repository as folder and worktree, and the second forecast could not read, naming the socket
