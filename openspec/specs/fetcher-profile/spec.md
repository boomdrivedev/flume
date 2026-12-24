# fetcher-profile Specification

## Purpose
The host's fetcher and its two profiles: `sluice`, which asks sluice host's head ask and calls no remote itself, and `git`, which fetches for flume at a launch alone, one time in each floor (`sluice-host-alone-fetches-and-only-when-an-act-asks`, `a-host-fetches-only-for-an-act-even-under-load`).

## Requirements

### Requirement: The sluice fetcher reads a head through sluice host's refresh

The sluice fetcher SHALL read the head of a branch on a remote by one `refresh` ask on sluice host's socket naming the repository as its folder, the branch, the remote and `json`, reading past each line sluice host sends while it fetches. Exit 0 SHALL give the document's revision, 1 that the remote lacks the branch, 2 that the repository lacks the remote, and 3 a refusal with the remote's words and the copy's age.

#### Scenario: Each exit of the refresh

- **WHEN** the unit test `the_head_is_asked_of_sluice_host_as_a_refresh` has a stand-in sluice host answer the refresh of `main` on `origin` with each exit, 0 at `R2`, 1, 2, and 3 with `R1` as fetched at `2026-12-12T10:00:00Z` and the words `could not read from remote`
- **THEN** the heads are `R2`, lacking, no such remote, and refused with the words and `as fetched at 2026-12-12T10:00:00Z`, and the stand-in logged one `refresh` ask for each, naming the folder, `main`, `origin` and `json`

#### Scenario: A refresh that takes its time

- **WHEN** the same test's stand-in sends two `stderr` lines, `waiting: sluice host is fetching for the refresh`, before its `output`
- **THEN** the head is the output's revision

#### Scenario: A remote the copy lacks

- **WHEN** the head of `main` on `upstream` is read in a repository whose copy has no remote `upstream`
- **THEN** it is no such remote, and the stand-in logged no ask

### Requirement: The sluice fetcher refuses a sluice host it cannot ask

The sluice fetcher SHALL refuse a head and a record, with no ask, where sluice host's hello names a version before 0.129.0, by SemVer precedence with a prerelease below its release, or names no version, naming what it named and 0.129.0; and SHALL refuse them in the socket's words where no sluice host answers, it sends an `error` line, or no line comes within the bound of each line. It SHALL start no sluice host and no `sluice` command.

#### Scenario: A sluice host too old for the head ask

- **WHEN** the unit test `a_sluice_host_before_0_129_0_is_asked_no_head` has a stand-in sluice host whose hello names, in turn, `0.126.0` and `0.129.0-pre.1`, and the head of `main` on `origin` is read
- **THEN** each is refused naming what the stand-in named and `0.129.0`, and the stand-in logged no ask

#### Scenario: A prerelease past the head ask

- **WHEN** the unit test `a_sluice_host_of_a_prerelease_past_0_129_0_is_asked_the_head` has a stand-in sluice host whose hello names `0.130.0-pre.1`, and the head of `main` on `origin` is read
- **THEN** the stand-in is asked the head, and the head is its answer's revision

#### Scenario: No sluice host answers

- **WHEN** the unit test `no_sluice_host_refuses_the_head` reads a head where no sluice host answers on the socket, and the profile's `sluice` is no program
- **THEN** it is refused in the socket's words, and no program ran

### Requirement: The sluice fetcher records a default branch through sluice host

The sluice fetcher SHALL ask that the copy record `origin/HEAD` by one `refresh` ask naming the repository, the remote `origin` and `json`, and no branch, and SHALL take it as recorded where the refresh exits 0 and refused with its words otherwise. A repository whose copy has no `origin` SHALL be answered recorded with no ask.

#### Scenario: A record of the default branch

- **WHEN** the unit test `the_default_branch_is_recorded_by_a_refresh_of_origin` records the default branch of a repository with `origin`, through a stand-in sluice host that exits 0, and then of one whose stand-in exits 3 with the words `could not read from remote`
- **THEN** the first is recorded and the second refused with the words, and the stand-in logged one `refresh` ask for each, naming `origin` and no branch

#### Scenario: A repository with no origin

- **WHEN** the same test records the default branch of a repository with no `origin`
- **THEN** it is recorded, and the stand-in logged no ask

### Requirement: The sluice fetcher calls no remote

The sluice fetcher SHALL start no git process and make no call to a remote for a head, a record or the copies, whatever the act (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).

#### Scenario: The acts through the sluice fetcher over real git

- **WHEN** the test `the_sluice_fetcher_calls_no_remote` reads the head of `main` on `origin` for a launch, a move, a submit and a take, 100 times each, and records the default branch 100 times, through a stand-in sluice host that answers each `refresh` from a clone whose `origin` counts each `upload-pack`
- **THEN** `origin` answers no call, and the stand-in logged 500 asks

### Requirement: The git fetcher fetches at a launch alone

The git fetcher SHALL read a head for a move, a submit and a take as the host's copy holds it, `refs/remotes/<remote>/<branch>`, with no call. For a launch, it SHALL make one fetch of the remote taking every branch to `refs/remotes/<remote>/`, pruned, which sets `<remote>/HEAD` where it is unset, then read the copy: lacking where it holds no such branch. It SHALL run no `git ls-remote`.

#### Scenario: A launch's head and an act's

- **WHEN** the unit test `a_launch_fetches_and_the_other_acts_read_the_copy` gives a scratch repository an `origin` two commits ahead of its copy, reads the head of `main` for a move, a submit and a take, then for a launch
- **THEN** the move, the submit and the take each give the copy's `main` with no call, and the launch gives `origin`'s `main` after one fetch

#### Scenario: A branch origin lacks

- **WHEN** the same test reads the head of `trial`, which `origin` does not hold, for a launch a floor later
- **THEN** it is lacking after one fetch, and no `git ls-remote` ran

#### Scenario: A branch origin dropped

- **WHEN** `origin` deletes `gone`, which the copy holds, and a launch reads its head a floor later
- **THEN** it is lacking, the fetch having pruned `origin/gone`

### Requirement: The git fetcher's launches within one floor make one call

The git fetcher SHALL join a fetch of a remote that began within one floor, 10 seconds on the host's clock, before a launch's head or a record, and take its answer or its refusal with no call. A launch in another flume process SHALL wait for a fetch in flight and take its answer. The record SHALL keep when each fetch began and ended, in flume's state folder.

#### Scenario: Launches within one floor

- **WHEN** the test `the_git_fetchers_launches_within_a_floor_call_once` reads the head of `main` for 20 launches within one floor on the fetcher's clock, a clone's `origin` counting each `upload-pack`, then for one launch a floor later
- **THEN** the 20 launches make 1 call, and the launch a floor later 1 more

#### Scenario: A refused fetch stands for its floor

- **WHEN** the unit test `a_refused_fetch_stands_for_its_floor` reads a launch's head with `origin` out of reach, then again within the floor, then once `origin` answers, a floor later
- **THEN** the first two are refused with git's words and the copy's age, the second with no call, and the third gives `origin`'s head after one call

#### Scenario: Two processes launch at once

- **WHEN** the unit test `a_launch_waits_for_the_fetch_in_flight` reads a launch's head through two fetchers over one state folder at once, from an `origin` whose `upload-pack` waits on the test
- **THEN** the remote answers one call, and both heads give its revision

### Requirement: The git fetcher records the default branch with its one fetch

The git fetcher SHALL record a default branch the copy lacks with the fetch a launch makes, joined within the floor, so that a launch that records it and reads its base makes one call. Where the fetch fails, the record SHALL be refused with git's words and the command that records it with no call, `git -C <git directory> remote set-head origin <branch>`.

#### Scenario: A repository made by git init and a push

- **WHEN** the test `a_launchs_record_of_the_default_branch_calls_once` records the default branch of a repository made by `git init` whose `main` was pushed to an `origin` that counts each call, then reads the head of `main` for a launch within the floor
- **THEN** `origin/HEAD` names `origin/main`, the head is `origin`'s `main`, and `origin` answered one call

#### Scenario: Origin out of reach

- **WHEN** the same test records the default branch of such a repository whose `origin` is out of reach
- **THEN** it is refused with git's words and `git -C <its git directory> remote set-head origin <branch>`, and `origin/HEAD` stays unset

### Requirement: The git fetcher gives the age of its fetch

The git fetcher's copies SHALL give, for each remote it fetched, when its last answered fetch began and ended and the words of a refusal that stands, from its record, with no call; and none for a repository it never fetched.

#### Scenario: The copy after a launch

- **WHEN** the unit test `the_git_fetchers_copies_are_its_record` reads the copies of a repository before any launch, after a launch's fetch at 1,000 seconds on the fetcher's clock, and after a refused fetch a floor later
- **THEN** the first gives no copy, the second `origin` begun at 1,000 with no refusal, and the third the same times with the refusal's words

### Requirement: Each fetcher says whether flume fetches for itself

The sluice fetcher SHALL give `sluice refresh` as its refresh, the command the sluice merge queue profile gives, formed as text with no ask of sluice host and no `sluice` command. The git fetcher SHALL give none. Each SHALL be the one that `[host] fetcher` of the managed layer binds, as every command's core binds it, so the guard and each act's base read one fact (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: The refresh of each fetcher bound

- **WHEN** the unit test `each_fetcher_says_whether_flume_fetches_for_itself` binds the host's fetcher as the core binds it, from a managed layer that gives `[host] fetcher = "sluice"`, one that gives `fetcher = "git"` and one that gives none, and asks each for its refresh
- **THEN** the first is `sluice refresh`, the same text as the sluice merge queue profile's refresh of a place, and the other two are none

### Requirement: The sluice fetcher keeps the bound and the halt of its asks

The sluice fetcher's copies for status SHALL end at the moment they are given, and SHALL be the last overview's, with its time and why, where sluice host does not answer by then. Each `refresh` it asks SHALL wait 60 seconds at most for each line and SHALL end as a halted call once its process's halt is set. The git fetcher's copies SHALL be its record, read with no wait (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Copies of a silent sluice host

- **WHEN** the unit test `the_sluice_fetchers_copies_end_at_their_bound` reads a repository's copies from a stand-in sluice host that answers, and again, the bound 300 milliseconds away, once it answers the hello alone
- **THEN** the second read ends within a second and gives the first's copies with the first's time and words that name sluice host

#### Scenario: A refresh halted

- **WHEN** the unit test `a_halt_ends_a_refresh` asks a head of a stand-in sluice host that sends a line and no answer, and sets the halt
- **THEN** the call ends halted within a second, with no head given
