# host-clones Specification

## Purpose
The host's one clone of a repository as flume's core reads it for a caller: the folder that the host gives for the repository's address, the copies that the host's fetcher keeps of it, and when it was last fetched, each read with no call to a remote, so another tool finds the clone through flume and keeps no rule of its own.

## Requirements

### Requirement: The core reads the host's clone of a repository and its last fetch

The core SHALL answer a read of the clone of `<owner>/<name>` with the address, the folder that the host gives for it, the copies that the host's fetcher keeps of that folder, each with its age at the host's clock as status gives it, and `fetched`: when the newest answered fetch of any of its remotes began. `fetched` SHALL be none where no fetch was answered or the copies could not be read (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`, `a-rule-two-tools-apply-has-one-owner`).

#### Scenario: A clone fetched from two remotes

- **WHEN** the engine scenario `the_clone_gives_its_folder_and_its_last_fetch` has the fake host keep the clone of `acme/atlas` at `/clones/acme/atlas`, the fake fetcher's copies of that folder give `origin` begun at `2026-12-12T10:00:00Z` and ended at `2026-12-12T10:00:02Z` and `mirror` begun at `2026-12-12T09:00:00Z`, the fake clock stands 180 seconds after `origin`'s fetch began, and the clone of `acme/atlas` is read
- **THEN** the answer gives `acme/atlas`, the folder `/clones/acme/atlas`, `fetched` `2026-12-12T10:00:00Z`, and the copies of `origin` with the age 180 and of `mirror` with the age 3,780

#### Scenario: A clone never fetched

- **WHEN** the same scenario has the fake fetcher's copies of the folder give `origin` with no fetch answered and the refusal `could not read from remote`, and reads the clone again
- **THEN** the answer gives the folder, no `fetched`, and the copy of `origin` with no age and the refusal's words

#### Scenario: Copies that could not be read

- **WHEN** the same scenario has the fake fetcher's copies of the folder be could not read, with the words `the fetcher's record could not be read`, and reads the clone again
- **THEN** the answer gives the folder, no `fetched`, and the copies as could not read with those words

### Requirement: A repository the host keeps no clone of reads as none

Where the host gives no folder for an address, the core SHALL answer the read with the address and no folder, no `fetched` and no copies, as an answer and not a refusal, and SHALL ask the host's fetcher nothing for it. An address that is not one owner and one name SHALL read as a repository the host keeps no clone of (`flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names`).

#### Scenario: No clone

- **WHEN** the engine scenario `a_repository_with_no_clone_reads_as_none` has the fake host keep no clone of `acme/gone`, and the clone of `acme/gone` is read
- **THEN** the answer gives `acme/gone` with no folder, no `fetched` and no copies, its exit is 0, and the fake fetcher logged no ask

### Requirement: A read of the clone fetches nothing

The core SHALL read a clone and its copies with no call to a remote: it SHALL ask the host's fetcher for its copies alone, never for a head or a record of a default branch, whatever the fetcher's profile. Over real git, the host's clone and the git fetcher's copies SHALL be read with no call to the clone's remote (`sluice-host-alone-fetches-and-only-when-an-act-asks`, `a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: Many reads over the fakes

- **WHEN** the engine scenario `a_read_of_the_clone_asks_no_head` reads the clone of `acme/atlas` 100 times over the fake host and fetcher of `the_clone_gives_its_folder_and_its_last_fetch`
- **THEN** the fake fetcher logged 100 `copies` asks, each naming `/clones/acme/atlas`, and no `head` and no `record_default_branch` ask

#### Scenario: Many reads over real git

- **WHEN** the test `the_clone_and_its_copies_are_read_with_no_call` reads the host's clone of a counted clone under a scratch root of clones, as the host's configuration names the root, and the git fetcher's copies of its folder, 100 times each
- **THEN** each read gives the clone's folder, and the clone's `origin` answered no call
