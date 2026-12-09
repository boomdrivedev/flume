## MODIFIED Requirements

### Requirement: The binding names a claims profile

The binding SHALL take `claims` from the `[profiles]` table as it takes `merge_queue`, a profile's name. A table that names none SHALL leave the claim store unbound, and a value that is not a profile's name SHALL be refused naming `profiles.claims` (`each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`).

#### Scenario: A repository that binds boom

- **WHEN** a scratch repository's `.config/flume.toml` gives `[profiles] claims = "boom"`
- **THEN** its binding names the claims profile `boom`

#### Scenario: A repository that binds no claims profile

- **WHEN** a scratch repository's `[profiles]` table names `place` and `merge_queue` alone
- **THEN** its binding names no claims profile

#### Scenario: A claims profile that is no name

- **WHEN** a scratch repository's `[profiles]` table gives `claims = 3`
- **THEN** reading its binding is refused naming `profiles.claims`
