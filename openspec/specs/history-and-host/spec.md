# history-and-host Specification

## Purpose
Git's history and the host's facts read for real beside the seams: the
commits of a place since its stage started and the repository's common
git directory; the host's clock, its secrets, the commands of flume's
that live, the bound its configuration states and the lock over its
room.

## Requirements

### Requirement: Git's history read in flume's own process

The core's reading of git's history SHALL be read in flume's own
process, starting no git process: a branch's head, whether a head holds
a commit a start does not, the newest commit at a head touching a path,
as `git log -1` gives it, and whether it is since a start, whether a
path is in a commit since a start, and whether a branch name is valid
(24, 25, C.1; `flumes-reads-start-no-git-process`).

#### Scenario: The history scenarios over git

- **WHEN** the history scenarios run against the reader over scratch repositories
- **THEN** each passes, a head reset to an ancestor of the start holding nothing since it

#### Scenario: The newest commit touching a path is git's

- **WHEN** the test `the_newest_commit_touching_a_path_is_gits` reads a table of scratch histories, a line of commits, a merge whose one side touches the path, a merge whose both sides touch it, a merge that changes it from both parents, and a commit that puts it back as it was, each at each of its heads
- **THEN** the newest commit touching the path, and whether it is since the start, equal what `git log -1 --format=%H <head> -- <path>` and `git merge-base --is-ancestor` give for each case

### Requirement: The default branch read in flume's own process

The repository's default branch SHALL be read in flume's own process,
with no git process and no call to a remote, as the one `origin/HEAD`
names in the host's copy, and as the one its common git directory's
`HEAD` names only where it has no `origin`, never a branch that names no
commit. Where `origin/HEAD` is unset, it SHALL be none, with words
naming the command that records it, `remote set-head origin <branch>`
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 132, C.7).

#### Scenario: The default branch is the remote's

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose default branch is `main`, and is fetched with no `origin/HEAD` set, and its default branch is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed, then again with its `HEAD` naming `main`
- **THEN** the first read gives none, with words naming `refs/remotes/origin/HEAD` and the command that records it, `remote set-head origin`, and runs no `git ls-remote`, leaving `origin/HEAD` unset; the second gives `main`; the third gives none, with words saying that its `HEAD` names `master`, which holds no commit; and the fourth gives `main` (20, 132, C.7)

### Requirement: The host's facts

The host's facts SHALL be its clock, a sleep, a secret of 32 random
bytes, a file's write time, a command of flume's named by process and
start time with whether it lives, the bound its configuration states,
and a host-wide lock over the room (41, 70, 75).

#### Scenario: Secrets never repeat

- **WHEN** a thousand secrets are taken
- **THEN** no two are equal

#### Scenario: The room lock is exclusive

- **WHEN** two processes take the room lock at once
- **THEN** the second takes it only after the first lets it go

### Requirement: The host's streams and pools

The host's facts SHALL give, as its configuration stands when asked,
its declared streams, the stream it names for a repository and kind
and the pool for a stream, each with the key it came from, and each
pool by name; none SHALL be kept between asks (32, 143, 144, C.7).

#### Scenario: A stream's pool and the host's

- **WHEN** the configuration gives `[streams.work] pool = "work"` and `[host] pool = "personal"`, and declares `personal` with no pool
- **THEN** the host names `work` for `work` from the stream, and `personal` for `personal` and `default` from the host (144)

### Requirement: A branch read at origin through git

The core's reading of git's history SHALL read a branch at `origin`
after `git fetch origin +refs/heads/<branch>:refs/remotes/origin/<branch>`,
and never a tracking ref an earlier fetch left in its place. It SHALL
say origin lacks the branch only where that fetch fails and `git
ls-remote --exit-code` exits 2, say so of a repository with no
`origin`, and answer any other failed fetch with git's words (9, 126,
C.1).

#### Scenario: A branch at origin

- **WHEN** a scratch repository's branch is read at origin with no `origin`, then once a bare remote beside it holds the branch two commits past the repository's own, then for a branch the remote lacks, then with the remote out of reach
- **THEN** the first says no origin, the second gives the remote's head and leaves the repository's own branch where it was, the third says origin lacks it, and the fourth gives git's words (9, C.1)

### Requirement: The answerer behind a stream

The host's facts SHALL give, for a stream, the role its sources declare
to stand behind it, an address of that stream, with the source that
declares it; none where no role stands behind it; and, where two do,
none, naming both. They SHALL read the sources as they stand when asked
and keep nothing between asks (143, 191, 193, C.7).

#### Scenario: Each stream's door

- **WHEN** the scratch host declares the streams `east` and `west`, and the scratch source `acme`'s roles file declares `east/operator` with `answerer = true`, and `west/operator` likewise
- **THEN** the host names `east/operator` for `east` and `west/operator` for `west`, each from `acme`, and none for `default`

#### Scenario: No answerer

- **WHEN** no source declares a role standing behind any stream
- **THEN** the host names none, for every stream

#### Scenario: Two behind one stream

- **WHEN** the sources `acme` and `beta` each declare a role of `east` standing behind it, `east/operator` and `east/ops`
- **THEN** the host names none for `east`, naming both roles and their sources

### Requirement: The roles a host answers with

The host's facts SHALL give every address a source declares with
`answers`, a run's, a standing agent's or a carried one's, each with
its stream and its words, as the sources stand when asked (28, 41, 132,
193).

#### Scenario: The host's roles

- **WHEN** `acme`'s roles file declares runs for `east/planner`, `east/ops` and `west/ops`, each with its `answers`, gives `east/design` a standing agent with its `answers`, carries `north/design` with its `answers`, and declares `east/reviewer` with no `answers`
- **THEN** the host gives `east/design`, `east/ops` and `east/planner` for `east`, `west/ops` for `west` and `north/design` for `north`, each with its words, and not `east/reviewer`

### Requirement: The repository's origin read in flume's own process

The repository's origin URL SHALL be read in flume's own process,
starting no git process, as `remote.origin.url` holds it in the
repository's configuration, a folder holding a bare repository beside
its worktrees reading the bare repository's, never rewritten by
`url.<base>.insteadOf`; none SHALL be read where the repository has no
`origin` (143, C.7).

#### Scenario: The origin's URL as written

- **WHEN** the history scenarios run against the reader over a scratch repository given the origin `https://user:token@github.com/acme/acme.git`, and again once `origin` is removed
- **THEN** the first read gives that URL as written and the second none (143)

#### Scenario: A rewritten origin read as configured

- **WHEN** a scratch repository's origin is `git@github.com:acme/acme.git` and its configuration rewrites that URL to a bare remote on the host by `url.<bare>.insteadOf`
- **THEN** its origin URL reads `git@github.com:acme/acme.git` (143, C.7)

### Requirement: The branch at origin as the copy holds it

The history SHALL give a branch at `origin` as the host's copy holds it,
`refs/remotes/origin/<branch>` as the last fetch left it, with no call
to a remote: none where the repository has no `origin`, and lacking
where the copy holds no such branch. A read that is no act, as an
offer's decision, SHALL read origin's branch this way
(`sluice-host-alone-fetches-and-only-when-an-act-asks`,
`a-host-fetches-only-for-an-act-even-under-load`; 9, 126).

#### Scenario: The history scenarios of the held branch

- **WHEN** the history scenario "a branch at origin as the host's copy holds it" runs over the fakes and over git, reading a repository with no `origin`, then a branch that a fetch read at `origin`, then a branch the copy holds none of
- **THEN** the first is none, the second the revision the fetch left, and the third lacking

#### Scenario: A branch no fetch brought, and origin out of reach

- **WHEN** the unit test `the_branch_at_origin_held_is_the_copys` gives a repository an `origin` two commits ahead and reads the branch as the copy holds it, fetches it, makes `origin` unreachable and reads it again
- **THEN** the first read is lacking, and the second gives the revision the fetch left

#### Scenario: The held branch read with no call

- **WHEN** the test `reads_of_status_settles_wakes_and_offers_call_no_remote` reads `main` at `origin` as the copy holds it 100 times in each of three clones whose `origin` counts each `upload-pack`, one of them with `origin` out of reach
- **THEN** `origin` answers no call, and the clone with its `origin/HEAD` and the clone whose `origin` is out of reach each give `main` as their fetch left it

### Requirement: Each git call goes through the child call

Each git process that flume starts SHALL run through the child call of
the flume process that starts it: in a process group of its own, with
its record under `children/` of flume's state folder while it runs. The
record SHALL be removed once the group has ended
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`,
`workers-end-with-their-owner`).

#### Scenario: A git call's group and record

- **WHEN** the unit test `a_git_call_runs_in_its_own_group_with_its_record` reads a branch at origin through a child call on a scratch state folder, from a remote whose `upload-pack` waits on the test, and reads the folder while it waits
- **THEN** the folder holds one record, which names the test's process and the word `git`, the git process leads a process group of its own, and once the test lets the `upload-pack` go, the read gives the remote's head and the folder holds no record

### Requirement: A call to a remote stops at the family's limit

A `git fetch` and a `git ls-remote` that flume runs SHALL each run for
weir-bounded's `TRY_FOR`, 30 seconds, at most. Past it, the call's whole
process group SHALL be ended, and the read SHALL be refused with words
that name the call, the remote and the limit. A git call that reaches
no remote SHALL take no limit
(`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

#### Scenario: The limit of each call

- **WHEN** the unit test `only_a_call_to_a_remote_has_a_limit` reads a branch at origin that the remote lacks and prunes the repository's worktrees through a child call that records each call
- **THEN** the `git fetch` and the `git ls-remote` each have the limit `TRY_FOR`, and every other call has no limit

#### Scenario: A remote that does not answer

- **WHEN** the unit test `a_fetch_past_its_limit_is_ended_whole` reads a branch at origin with a limit of 1 second, from a remote whose `upload-pack` sleeps 600 seconds
- **THEN** the read is refused with words that name the fetch, `origin` and `1s`, and no process of the call's group runs once the read is refused

### Requirement: A launch's fetch records the default branch through git

The record of a repository's default branch SHALL be one `git fetch` of
`origin`, taking each of its branches to `refs/remotes/origin/`, that
sets `origin/HEAD` where it is unset, then the default branch read from
the copy. Where the fetch fails, or sets no `origin/HEAD`, it SHALL be
refused with git's words and the command that records it, the copy's
`origin/HEAD` left unset (`sluice-host-alone-fetches-and-only-when-an-act-asks`;
20, 126).

#### Scenario: A repository made by git init and a push

- **WHEN** a repository made by `git init`, its `main` pushed to an `origin` that counts each call, with no `origin/HEAD`, has its default branch recorded, then its default branch and its binding read 100 times
- **THEN** the record gives `main` with one call to `origin` and leaves `origin/HEAD` naming `origin/main`, and the reads give `main` and the binding at `origin/main` with no call (20, 126)

#### Scenario: Origin out of reach

- **WHEN** such a repository whose `origin` is out of reach has its default branch recorded
- **THEN** it is refused with git's words and `git -C <its git directory> remote set-head origin <branch>`, and `origin/HEAD` stays unset (20, 126)

### Requirement: The record's fetch stops at the family's limit

The fetch that records the default branch SHALL run through the child
call, for weir-bounded's `TRY_FOR` at most, as each call to a remote
does. Past it, the record SHALL be refused with weir-bounded's words
and the command that records it with no call
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`,
`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

#### Scenario: The record's limit

- **WHEN** the unit test `the_record_of_the_default_branch_is_a_call_to_a_remote` records the default branch of a clone whose copy has no `origin/HEAD`, through a child call that records each call
- **THEN** the record gives `main`, its one `git fetch` has the limit `TRY_FOR`, and every other call has no limit
