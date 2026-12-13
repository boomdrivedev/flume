## MODIFIED Requirements

### Requirement: A launch records the default branch its copy lacks

A launch SHALL read its repository's default branch from the host's
copy. Where the repository has `origin` and the copy names none, the
launch SHALL record it with one fetch of `origin` before it reads its
binding, its default base or a checkout's base, and SHALL make no such
fetch where the copy names one. Where the record is refused, the launch
SHALL be refused naming git's words and the command that records it,
nothing made (`sluice-host-alone-fetches-and-only-when-an-act-asks`;
20, 126).

#### Scenario: A copy that names no default branch

- **WHEN** a fix is launched on `main` over the fakes in a repository whose copy names no default branch of `origin`, whose default branch is `main`, then a second fix is launched there
- **THEN** the first launch records `main` with one call before it reads its binding, and is cut at origin's `main`; the second makes no such call; and git's history then gives `main` with no call (20, 126)

#### Scenario: Origin out of reach

- **WHEN** a fix is launched in a repository whose copy names no default branch and whose `origin` is out of reach
- **THEN** the launch is refused naming git's words and `remote set-head origin`, and nothing is made (2, 20)

#### Scenario: An offer naming no base

- **WHEN** a host decides an offer that names no base, of a repository whose clone's copy names no default branch, and its take settles
- **THEN** the decision records nothing and takes the offer, and the take's launch cuts the place from `main`, recorded by one call (20, 126)

#### Scenario: A role naming no base

- **WHEN** a role whose entry names no base is woken in a repository whose copy names no default branch
- **THEN** its run is cut from `main`, recorded by one call (20, 126)

#### Scenario: A standing role's checkout

- **WHEN** a standing role is woken with a repository whose copy names no default branch
- **THEN** its checkout of that repository is at `main`, recorded by one call (20, 126)
