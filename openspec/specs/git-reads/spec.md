# git-reads Specification

## Purpose
What flume reads of a repository in its own process, with no git process: the refs, objects, trees, configuration and worktrees that status, each settle, each wake and each offer read, and the acts and calls to a remote for which flume still starts git.

## Requirements

### Requirement: Reads start no git process

flume SHALL read a repository's refs, the commits and files of a revision, a tree's paths, ancestry, configuration, common folder, worktrees with their locks and a worktree's status in its own process. A read of status, a settle, a wake or an offer, and each read of git's history and of the place, change, kinds and merge queue profiles, SHALL start no git process (`flumes-reads-start-no-git-process`).

#### Scenario: 100 rounds of reads start no git process

- **WHEN** the test `reads` puts a `git` that counts each call made by the test's own process first on its path, over a clone with five bolts, a live place holding uncommitted and untracked work in a locked worktree, a change and kinds, and runs 100 rounds of each read that status, a settle, a wake and an offer make of git's history and of the real place, change, kinds and merge queue profiles
- **THEN** the counting `git` counts no call, and each read gives what the copy holds: each bolt's head, the place's branch, head and work, the change's tasks and planning, the kinds and the binding

#### Scenario: A read that git cannot answer

- **WHEN** the same test reads a revision the clone does not hold, a path the revision lacks and a folder that holds no repository
- **THEN** each read answers as it answered through git, none, nothing or the words saying why, and the counting `git` counts no call

### Requirement: Reads read no git state through a program

A read of status, a settle, a wake or an offer SHALL read no git state through a program that flume starts. A settle's forecast of a base place's branch SHALL ask the merge queue's resident on its socket, and SHALL start no program (`flumes-reads-start-no-git-process`).

#### Scenario: A settle's forecast starts no program

- **WHEN** the unit test `the_forecast_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice` gives the sluice profile a `sluice` that is no program, and a stand-in sluice host answers the forecast on its socket
- **THEN** the forecast gives the stand-in's answer, and no program ran

### Requirement: git runs only for an act or a call to a remote

flume SHALL start git only for an act that writes a repository, a place's cut, a worktree's removal or prune, a checkout's move, or a branch's removal with the check of its changes against its base that the removal makes, or for the git fetcher's one fetch at a launch. flume SHALL run no `git ls-remote`, and on a host whose fetcher is sluice, no fetch. Each such call SHALL start git as it did (`flumes-reads-start-no-git-process`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: An act starts git

- **WHEN** the test `reads`, after its rounds of reads, moves a checkout to another revision under the counting `git`
- **THEN** the counting `git` counts the move's calls, and the checkout stands at the revision

#### Scenario: The sluice fetcher starts no git

- **WHEN** the test `reads` reads the head of `main` for a launch through the sluice fetcher, a stand-in sluice host answering its refresh, under the counting `git`
- **THEN** the counting `git` counts no call

### Requirement: A keep of the main checkouts reads in flume's own process

A keep of the main checkouts SHALL read each clone's refs, configuration and worktrees, and each checkout's status, its HEAD's commits that origin's refs lack and how far behind origin it stands, in flume's own process. A keep at which no checkout is made, moved, recorded or removed SHALL start no git process (`flumes-reads-start-no-git-process`).

#### Scenario: A quiet keep starts no git process

- **WHEN** the test `reads`, after its rounds of reads, keeps twice the main checkouts of a clone whose checkout stands at origin's tip, another's that holds a change and is left, and a dropped repository's that holds a commit, under the counting `git`
- **THEN** the counting `git` counts no call

### Requirement: A main checkout's acts start git

A main checkout's make, move and removal, and its records in the clone, are acts that write a repository. flume SHALL start git for each of them through the child call, and for no read of a keep (`flumes-reads-start-no-git-process`, `flume-host-changes-a-clone-only-through-the-hosts-git`).

#### Scenario: A main checkout's move starts git

- **WHEN** the test `reads` moves origin's `main` of the clone whose checkout stands at origin's tip, fetches the clone, and keeps the main checkouts under the counting `git`
- **THEN** the counting `git` counts the move's call and the records' two, and the checkout stands at origin's new tip
