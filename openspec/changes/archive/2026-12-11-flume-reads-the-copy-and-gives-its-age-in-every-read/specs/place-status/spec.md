## MODIFIED Requirements

### Requirement: Status names what a repository lacks and fetches nothing for it

Where the merge queue of a repository is not ready, status SHALL give
words that name the file or the table that is missing. Status SHALL
read a repository as the host's copy holds it, and make no call to a
remote and no head ask (`sluice-host-alone-fetches-and-only-when-an-act-asks`;
core.15).

#### Scenario: No declaration

- **WHEN** status names a repository whose default branch holds no `.config/flume.toml`
- **THEN** its merge queue is not ready, and its words say that the branch holds no `.config/flume.toml`. Each of flume's own kinds lands, and the binding refuses it with those words

#### Scenario: A declaration that names no merge queue

- **WHEN** status names a repository whose `.config/flume.toml` has a `[profiles]` table with no `merge_queue`
- **THEN** the merge queue's words say that the declaration names no `merge_queue` in its `[profiles]`

#### Scenario: Nothing fetched

- **WHEN** status names a repository that binds a merge queue
- **THEN** the kinds seam's read of the binding is the held one, and the merge queue is asked only whether it lands the default branch and for its copies

## ADDED Requirements

### Requirement: Status gives the age of the copy

Status SHALL give `copies` beside each place's base and head, each
checkout of a standing role and each repository's binding: each copy
of the repository that its merge queue keeps, with its remote, when its
last answered fetch began and ended, a refusal that stands, and its
`age` in seconds at the ask; or why they could not be read. It SHALL
ask each repository's merge queue once for every place of it
(`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A bolt's copy and its age

- **WHEN** the fake merge queue keeps `origin`'s copy of the repository begun at 1,000 seconds and ended at 1,002, two bolts of it are live, and status of every place is asked at 1,060 seconds
- **THEN** each bolt gives one copy of `origin` begun at 1,000, ended at 1,002, with no refusal and an `age` of 60, and the fake merge queue was asked for its copies once

#### Scenario: Copies that could not be read

- **WHEN** the fake merge queue cannot give its copies, saying why
- **THEN** each of its places gives `copies` as could not read, with the merge queue's words, and its other facts as before

#### Scenario: A repository's copy

- **WHEN** status names a repository that binds the fake merge queue, which keeps `origin`'s copy fetched once
- **THEN** the repository gives that copy beside its binding, with its age
