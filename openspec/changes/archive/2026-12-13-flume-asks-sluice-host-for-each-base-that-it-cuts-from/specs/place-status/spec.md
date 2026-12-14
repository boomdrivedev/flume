## MODIFIED Requirements

### Requirement: Status gives the age of the copy

Status SHALL give `copies` beside each place's base and head, each
checkout of a standing role and each repository's binding: each copy
its merge queue keeps, or the host's fetcher where it binds none, with
its remote, when its last answered fetch began and ended, a refusal
that stands, and its `age` in seconds at the ask; or why they could not
be read. It SHALL read each repository's merge queue once, its
submissions and copies together
(`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A bolt's copy and its age

- **WHEN** the fake merge queue keeps `origin`'s copy of the repository begun at 1,000 seconds and ended at 1,002, two bolts of it are live, and status of every place is asked at 1,060 seconds
- **THEN** each bolt gives one copy of `origin` begun at 1,000, ended at 1,002, with no refusal and an `age` of 60, and the fake merge queue was asked for its copies once and for its submissions once

#### Scenario: Copies that could not be read

- **WHEN** the fake merge queue cannot give its copies, saying why
- **THEN** each of its places gives `copies` as could not read, with the merge queue's words, and its other facts as before

#### Scenario: A repository's copy

- **WHEN** status names a repository that binds the fake merge queue, which keeps `origin`'s copy fetched once
- **THEN** the repository gives that copy beside its binding, with its age

#### Scenario: A repository that binds no merge queue

- **WHEN** a fix is launched at 1,000 seconds in a repository whose binding names no merge queue, the fake fetcher keeping `origin`'s copy from that launch, and status of the place and of the repository is asked at 1,030 seconds
- **THEN** each gives one copy of `origin` begun at 1,000 with an `age` of 30, and the fake fetcher was asked for its copies with no call to a remote
