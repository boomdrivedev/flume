# inbox-profile Specification

## Purpose
The inbox seam's `millpond` profile: how it reads a drive's settings and this host's name with millpond's own commands, the one source it writes for the drive's follows, when it records nothing, and how it records new settings and refuses.

## Requirements

### Requirement: The profile reads the drive's settings as millpond answers them

The `millpond` profile SHALL read a drive's settings by `millpond settings --drive <drive> --json`, run from `PATH`, taking `recorded.text`, or none where `recorded` is null. Where millpond exits other than 0, the profile SHALL refuse with millpond's words and record nothing.

#### Scenario: Settings recorded and none

- **WHEN** the test `the_profile_reads_the_settings_as_millpond_answers_them` in `crates/flume/tests/profiles/inbox_millpond.rs` keeps the follows of `atlas` through the profile over a stand-in millpond that answers `recorded` null, and then one that answers recorded text
- **THEN** the stand-in logs `settings --drive atlas --json` first at each keep

#### Scenario: millpond refuses the read

- **WHEN** the same test's stand-in exits 1 at the read, saying `millpond: the store of atlas is held`
- **THEN** the keep is refused with `the store of atlas is held`, and the stand-in logs no `--set`

### Requirement: The source names each repository of each follow with its packages

The profile SHALL write the drive's follows in one source of the settings, the adapter `headwater-follows`, whose `config.follows` holds one entry for each repository of each follow, in the order given: the follow's id as `follow`, the repository as `repository`, and its packages as `packages`. A follow that reads no repository SHALL have no entry. Each key is a draft that the person settles on the configuration page.

#### Scenario: Two follows, one reading no repository

- **WHEN** the test `the_source_names_each_repository_of_each_follow` keeps, over a stand-in that answers no settings, a follow reading `madswan/web` and `madswan/api`, each with one package, and a follow reading none
- **THEN** the text recorded holds `[adapters.headwater-follows]` and two entries under `config.follows`, `madswan/web` and then `madswan/api`, each naming the first follow's id and its package, and no entry names the second follow

### Requirement: A source made new runs on this host each hour

Where the settings hold no `headwater-follows` source and the follows have an entry, the profile SHALL add the source with `host`, millpond's name of this host from `millpond status --drive <drive> --json`, and `schedule` `0 * * * *`, beside every other table, key and comment of the recorded text, as recorded.

#### Scenario: A source added to a person's settings

- **WHEN** the test `a_new_source_runs_on_this_host_each_hour` keeps one follow over a stand-in whose status names the host `deneb` and whose recorded text holds a comment, `limit = 4096` and `[adapters.headwater]` with its own host and schedule
- **THEN** the text recorded holds the comment, `limit = 4096` and `[adapters.headwater]` as recorded, and `[adapters.headwater-follows]` with `host = "deneb"`, `schedule = "0 * * * *"` and the follow's entry

### Requirement: A source that stands keeps its host and schedule

Where the settings hold the `headwater-follows` source, the profile SHALL replace its `config.follows` alone, and keep its `host`, its `schedule` and each other key as recorded, asking millpond no status.

#### Scenario: A source moved by a person

- **WHEN** the test `a_standing_source_keeps_its_host_and_schedule` keeps two follows over recorded text whose `headwater-follows` source names `host = "vega"`, `schedule = "*/30 * * * *"` and one entry of the first follow
- **THEN** the text recorded names `vega`, `*/30 * * * *` and both follows' entries, and the stand-in logs no `status`

### Requirement: Settings that name each follow as it stands record nothing

Where the source's entries are those the follows give, the entries taken as a set and each entry's packages as a set, the profile SHALL record nothing and answer `Alike`. With no settings recorded and no entry to name, it SHALL record nothing and answer `Alike`.

#### Scenario: The same follows in another order

- **WHEN** the test `settings_that_name_each_follow_record_nothing` keeps two follows over recorded text whose source names their entries in the other order, and then keeps no follow over a stand-in that answers no settings
- **THEN** each keep answers `Alike`, and the stand-in logs no `--set`

### Requirement: The source goes whole when no entry remains

Where the settings hold the `headwater-follows` source and the follows give no entry, the profile SHALL record the settings without the source, every other table, key and comment as recorded. A follow that ends SHALL leave the source with the others' entries.

#### Scenario: A follow ends, then the last

- **WHEN** the test `the_source_goes_when_no_follow_remains` keeps one of two follows over recorded text whose source names both, and then keeps no follow over the text then recorded
- **THEN** the first text recorded names the kept follow's entries alone, and the second holds no `headwater-follows` and every other table as recorded

### Requirement: New settings are recorded by millpond settings --set

The profile SHALL write the new text to a file of its own in the system's temporary folder, run `millpond settings --drive <drive> --set <file> --json`, remove the file, and answer `Recorded` at exit 0. At any other exit it SHALL refuse with millpond's words, the text after `millpond: `.

#### Scenario: Recorded, then refused

- **WHEN** the test `new_settings_are_recorded_by_millpond` keeps one follow over a stand-in that exits 0 at `--set`, and then over one that exits 1 saying `millpond: the settings: adapters.headwater-follows.schedule is missing`
- **THEN** the first answers `Recorded` and the stand-in logged the file's text, the second is refused with `the settings: adapters.headwater-follows.schedule is missing`, and no file of the profile's stays in the temporary folder

### Requirement: Recorded text that is no TOML is never written over

Where the recorded text does not parse as TOML, the profile SHALL refuse naming the drive and why, and SHALL record nothing.

#### Scenario: Text that does not parse

- **WHEN** the test `settings_that_are_no_toml_are_never_written_over` keeps one follow over a stand-in whose recorded text is `limit = `
- **THEN** the keep is refused naming `atlas` and the parse's words, and the stand-in logs no `--set`

### Requirement: A run of millpond stops at its bound

The profile SHALL end a run of millpond that has not exited within 120 seconds, and refuse naming the command and the bound. No run SHALL outlive the keep that started it (`a-leaked-child-fails-its-test`).

#### Scenario: A run that hangs

- **WHEN** the unit test `a_run_of_millpond_stops_at_its_bound` runs, with the bound set to 1 second, a stand-in millpond that sleeps at `--set`
- **THEN** the keep is refused naming `millpond settings` and the bound, and the stand-in's process has ended

### Requirement: The inbox scenarios pass over the profile

The profile SHALL pass every scenario of the inbox seam in the conformance suite, over a stand-in millpond that keeps one drive's settings text in its scratch folder (`one-conformance-suite-holds-every-profile-to-flumes-contracts`).

#### Scenario: The seam's scenarios

- **WHEN** the test `the_inbox_scenarios_pass_over_the_profile` runs the inbox seam's scenarios against the profile
- **THEN** each passes
