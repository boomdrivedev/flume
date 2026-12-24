## MODIFIED Requirements

### Requirement: A launch that names an origin keeps it on the host

A launch that names a claims origin SHALL keep it in its drive's notes, a document of the host's own, with what launching the kind again needs: the claims profile, the repository's folder, the place, its kind and any declaration its launch carried, its name, base, priority, recipients and intent, and no stream. The entry SHALL stay after the place is tidied. A later launch that names the same origin SHALL replace it.

#### Scenario: An origin kept after the tidy

- **WHEN** `study--cache` is launched in `acme` on `main` in the stream `east` at priority 3 with the recipient `ops`, the fake claim store naming its origin `elaboration:acme/study--cache`, and the place is later dropped and tidied
- **THEN** the drive's notes hold `elaboration:acme/study--cache` with the claims profile, the repository's folder, the place, `study`, `cache`, `main`, 3 and `ops`, and no stream

#### Scenario: A later place of the same origin

- **WHEN** a second `study--cache` is launched after the first was tidied, on the base `trial`, and the fake claim store names the same origin
- **THEN** the drive's notes hold the origin once, with the second place and `trial`

#### Scenario: A kind that proposes nothing

- **WHEN** a kind none of whose stages proposes is launched
- **THEN** the drive's notes hold nothing for it, and the fake claim store records no call

#### Scenario: An origin an earlier release kept with its stream

- **WHEN** the unit test `a_drives_notes_and_a_places_notes_of_round_trip` reads a drive's notes whose origin holds `stream = "east"`, as an earlier release wrote it, and writes them again
- **THEN** the origin reads with each other field as written, and the notes written hold no `stream`

### Requirement: The new place is launched as the earlier place's

The new place SHALL run the earlier place's kind, by its source and name, at its base's current revision, or the declaration that place's launch carried. It SHALL be in the same repository and drive, on the same base, at the same priority, with the same recipients and intent, and with no settings, holds or mark. Its launch SHALL name no stream: it takes its stream by the host's order, never the earlier place's. It SHALL keep the earlier place, its origin, the send's entry and its stem.

#### Scenario: The place launched for a send

- **WHEN** ada's send in entry 3712 notes a version of `elaboration:acme/study--cache`, which ran in `east` by its launch and is kept with `main`, priority 3 and the recipient `ops`, the host's selector of `match = { kind = "study" }` gives `stream = "talks"`, and the repository's `study` is now at version 2
- **THEN** a place of `study@2` is launched in `acme` on `main` in `talks`, from `host-kind`, and not in `east`, at priority 3 with the recipient `ops` and no holds, and status gives it the earlier place `study--cache`, its origin and entry 3712 (143, 203)

#### Scenario: A kind its launch carried

- **WHEN** the earlier place ran a kind its launch carried as a declaration
- **THEN** the new place's launch carries the same declaration

#### Scenario: The new place proposes under its own origin

- **WHEN** the new place's kind proposes, and the fake claim store names its origin `elaboration:acme/study--cache-notes-3712`
- **THEN** its stage's prompt names that origin, and the drive's notes keep it beside `elaboration:acme/study--cache`
