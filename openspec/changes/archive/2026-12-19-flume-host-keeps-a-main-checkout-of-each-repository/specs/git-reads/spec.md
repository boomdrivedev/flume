# Spec Delta

## ADDED Requirements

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
