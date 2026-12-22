# Spec Delta

## ADDED Requirements

### Requirement: The sluice fetcher keeps the bound and the halt of its asks

The sluice fetcher's copies for status SHALL end at the moment they are given, and SHALL be the last overview's, with its time and why, where sluice host does not answer by then. Each `refresh` it asks SHALL wait 60 seconds at most for each line and SHALL end as a halted call once its process's halt is set. The git fetcher's copies SHALL be its record, read with no wait (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Copies of a silent sluice host

- **WHEN** the unit test `the_sluice_fetchers_copies_end_at_their_bound` reads a repository's copies from a stand-in sluice host that answers, and again, the bound 300 milliseconds away, once it answers the hello alone
- **THEN** the second read ends within a second and gives the first's copies with the first's time and words that name sluice host

#### Scenario: A refresh halted

- **WHEN** the unit test `a_halt_ends_a_refresh` asks a head of a stand-in sluice host that sends a line and no answer, and sets the halt
- **THEN** the call ends halted within a second, with no head given
