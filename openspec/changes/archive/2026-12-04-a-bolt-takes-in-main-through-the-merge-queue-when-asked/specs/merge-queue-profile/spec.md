## ADDED Requirements

### Requirement: sluice takes a base into a base place's branch by name

The sluice profile SHALL answer take by `sluice submit <branch> --head
<base> --drive <drive> --no-wait --json` run in the repository, read as
any submit's answer, and read-taken from sluice's records of the
branch, the newest entry whose `from.head` is the base, with its words,
its files and its `head` as the revision a conflict is found at,
running no `sluice inbox` for it. Its queue SHALL move by sluice's host
process (99, 112, 117, 124, 125, 212, C.6; sluice 124).

#### Scenario: A base taken into a base place's branch over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a change lands on `main`, and flume takes `main` into `train/a` and reads it until it is decided, no sluice command of the test's or flume's stepping the queue
- **THEN** sluice's host process landed the take on `train/a` with no worktree on it anywhere, `train/a` on the stand-in origin holds `main`'s new revision, flume read the landing from sluice's records of `train/a` with no `sluice inbox` run for it, and read-submission of `train/a` gives no submission (14, 202, 212)

#### Scenario: A take in conflict over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*`, a fix lands a change to `README.md` on `train/a`, another change to `README.md` lands on `main`, and flume takes `main` into `train/a` and reads it until it is decided
- **THEN** read-taken gives it in conflict on `README.md` at `main`'s revision, the entry's `head`, with sluice's words, and `train/a` stands where it stood (112, 212)
