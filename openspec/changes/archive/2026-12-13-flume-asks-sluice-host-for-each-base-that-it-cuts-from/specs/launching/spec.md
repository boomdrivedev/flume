## MODIFIED Requirements

### Requirement: A place is cut where its base's current revision lives

A launch SHALL cut its place at the base's current revision: where a
merge queue lands the base, its head where the merge queue's profile
says it lives, read through the host's fetcher; otherwise at
`origin/<base>`, read through the host's fetcher; and at the host's own
branch only where the repository has no `origin` or origin holds no
such branch. A head the fetcher refuses SHALL refuse the launch,
nothing made. The place SHALL keep where its base was read (9, 56, 126,
C.1, S92).

#### Scenario: A base no merge queue lands, its local copy lagging origin

- **WHEN** a fix is launched in a clone bound to no merge queue whose own `main` lags origin's by two commits, or under a merge queue that lands no `main`
- **THEN** the place is cut at origin's `main` after the fetcher's head of it for a launch, the clone's own `main` is left where it was, and status gives `base_from` `origin` (9, 126, C.1)

#### Scenario: A base origin lacks

- **WHEN** a fix is launched on `trial`, a branch the clone holds and origin does not, or in a repository with no `origin`
- **THEN** the place is cut at the host's own branch, and status gives `base_from` `origin-lacks` or `no-origin` (9, 56, C.1)

#### Scenario: A fetch from origin that fails

- **WHEN** a fix is launched on `main` with origin out of reach
- **THEN** the launch is refused naming the fetcher's words for `main` on origin, and nothing is made (2, 9)

#### Scenario: A base the merge queue lands

- **WHEN** a fix is launched in a clone whose merge queue lands `main` on a remote of its own, where the fetcher holds it at a revision other than origin's
- **THEN** the place is cut where the merge queue says, origin's `main` never read for it, and status gives `base_from` `merge-queue` (9, 126)

### Requirement: A launch records the default branch its copy lacks

A launch SHALL read its repository's default branch from the host's
copy. Where the copy names none, it SHALL ask the host's fetcher to
record it before it reads its binding, its default base or a checkout's
base, then read it from the copy, else take the branch the copy names.
It SHALL make no such ask where the copy names one, and be refused only
for the fetcher's words or a copy that names no branch
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 126).

#### Scenario: A copy that names no default branch

- **WHEN** a fix is launched on `main` over the fakes in a repository whose copy names no default branch of `origin`, whose default branch is `main`, then a second fix is launched there
- **THEN** the first launch asks the fetcher for one record before it reads its binding, and is cut at origin's `main`; the second asks no record; and git's history then gives `main` with no call (20, 126)

#### Scenario: Origin out of reach

- **WHEN** a fix is launched in a repository whose copy names no default branch and whose `origin` is out of reach
- **THEN** the launch is refused naming the fetcher's words, and nothing is made (2, 20)

#### Scenario: A record that sets no default branch

- **WHEN** a fix is launched over the fakes in a repository whose copy names no default branch, the fake fetcher answers its record and sets none, and the copy names `main`
- **THEN** the launch is cut at origin's `main`, and is not refused for the copy naming no default branch (20, 126)

#### Scenario: An offer naming no base

- **WHEN** a host decides an offer that names no base, of a repository whose clone's copy names no default branch, and its take settles
- **THEN** the decision records nothing and takes the offer, and the take's launch cuts the place from `main`, recorded by one ask (20, 126)

#### Scenario: A role naming no base

- **WHEN** a role whose entry names no base is woken in a repository whose copy names no default branch
- **THEN** its run is cut from `main`, recorded by one ask (20, 126)

#### Scenario: A standing role's checkout

- **WHEN** a standing role is woken with a repository whose copy names no default branch
- **THEN** its checkout of that repository is at `main`, recorded by one ask (20, 126)

## ADDED Requirements

### Requirement: Each act reads its base through the host's fetcher

A launch, a launch from a won take, a move of a standing role's checkout, a submit of a base place by name and a take SHALL each read the head of their base through the host's fetcher, naming the act, where the merge queue says the base lives on a remote; and a launch and a move SHALL read `origin` through it where no merge queue lands the base. The core SHALL make no other call to a remote for them (`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The acts' asks

- **WHEN** the conformance scenario `acts: each act asks the fetcher once for its base`, over a bolt's base place on `main`, the fake merge queue landing both on its remote, launches a fix on the bolt, launches one on `trial`, which it lands not, starts a standing role with one checkout of `main`, asks the base place to take `main` in, and retries its submission once no place on it is live
- **THEN** the fake fetcher logs, from the first of these acts, one `head` for each, naming `launch`, `launch`, `move`, `take` and `submit`, and no other ask

#### Scenario: An engine built with no fetcher

- **WHEN** the unit test `an_engine_with_no_fetcher_reads_no_base` launches a fix over the fakes through an engine built with no fetcher
- **THEN** it is refused naming that the engine has no fetcher, and nothing is made

### Requirement: The calls to a remote count each record of a default branch

The count of the calls to a remote SHALL count each record of a default branch that a launch asks of the host's fetcher. A record SHALL be asked at a launch alone, never at an offer's decision, a settle or a status, and only where the copy names no default branch (`a-host-fetches-only-for-an-act-even-under-load`; 20, 126).

#### Scenario: The calls of a launch over a copy with no default branch

- **WHEN** 100 decisions of an offer naming no base into a stream with no room run over the fakes in a repository whose copy names no default branch, then a fix is launched there, then 100 rounds of a settle, a status of every place and a decision run, six seconds of the fake host's clock apart, then a second fix is launched there
- **THEN** the fake fetcher logs one `record_default_branch`, at the first launch, and none for the decisions, the rounds or the second launch, and no `head` for the rounds
