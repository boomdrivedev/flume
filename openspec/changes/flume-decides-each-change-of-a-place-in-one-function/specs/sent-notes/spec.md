# Spec Delta

## ADDED Requirements

### Requirement: A launch for notes waits while the merge queue cannot be read

A launch for notes that is refused since the merge queue could not be read, or since the host's fetcher refused the head of its base or the record of the repository's default branch, SHALL stay owed and be asked again at each settle, and flume's log SHALL say once that it waits, naming the new place and the entry.

#### Scenario: The merge queue away

- **WHEN** ada's send in entry 3712 is read while the merge queue cannot be read, three settles run before it can, and three more while the fetcher refuses the head of `main`
- **THEN** the launch stays owed and is not held refused, the log names it once, and the next settle launches `study--cache-notes-3712`

### Requirement: A launch that names an origin records it on the host

A launch that names a claims origin SHALL keep it in its drive's notes, events of the store of the host, with what launching the kind again needs: the claims profile, the repository's folder, the place, its kind and any declaration its launch carried, its name, base, priority, recipients and intent, and no stream. The entry SHALL stay after the place is tidied. A later launch that names the same origin SHALL replace it.

#### Scenario: An origin kept after the tidy

- **WHEN** `study--cache` is launched in `acme` on `main` in the stream `east` at priority 3 with the recipient `ops`, the fake claim store naming its origin `elaboration:acme/study--cache`, and the place is later dropped and tidied
- **THEN** the drive's notes hold `elaboration:acme/study--cache` with the claims profile, the repository's folder, the place, `study`, `cache`, `main`, 3 and `ops`, and no stream

#### Scenario: A later place of the same origin

- **WHEN** a second `study--cache` is launched after the first was tidied, on the base `trial`, and the fake claim store names the same origin
- **THEN** the drive's notes hold the origin once, with the second place and `trial`

#### Scenario: A kind that proposes nothing

- **WHEN** a kind none of whose stages proposes is launched
- **THEN** the drive's notes hold nothing for it, and the fake claim store records no call

## REMOVED Requirements

### Requirement: A launch that names an origin keeps it on the host

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A launch that names an origin records it on the host".
