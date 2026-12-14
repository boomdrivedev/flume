## MODIFIED Requirements

### Requirement: git runs only for an act or a call to a remote

flume SHALL start git only for an act that writes a repository, a place's cut, a worktree's removal or prune, a checkout's move, or a branch's removal with the check of its changes against its base that the removal makes, or for the git fetcher's one fetch at a launch. flume SHALL run no `git ls-remote`, and on a host whose fetcher is sluice, no fetch. Each such call SHALL start git as it did (`flumes-reads-start-no-git-process`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: An act starts git

- **WHEN** the test `reads`, after its rounds of reads, moves a checkout to another revision under the counting `git`
- **THEN** the counting `git` counts the move's calls, and the checkout stands at the revision

#### Scenario: The sluice fetcher starts no git

- **WHEN** the test `reads` reads the head of `main` for a launch through the sluice fetcher, a stand-in sluice host answering its refresh, under the counting `git`
- **THEN** the counting `git` counts no call
