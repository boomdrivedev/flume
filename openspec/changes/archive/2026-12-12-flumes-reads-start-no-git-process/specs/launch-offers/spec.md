## ADDED Requirements

### Requirement: A host decides an offer from its copy

flume host SHALL resolve an open offer's launch for its take or its decline with the base as the host's copy holds it: where its merge queue lands it, else `origin/<base>`, else the clone's own branch, with no call to a remote and no git process. Only a launch from a won take SHALL read its base as a launch reads it (`flumes-reads-start-no-git-process`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A decision reads the copy

- **WHEN** the engine scenario `an_offers_decision_reads_the_copy` brings an offer of a clone whose merge queue lands its base, then one of a clone whose binding names no merge queue, and flume host decides the store's offers three times
- **THEN** the store holds a take of each, the fakes log no `origin_branch` and no `base_revision`, and each take's kinds were read at the base as the copy holds it
