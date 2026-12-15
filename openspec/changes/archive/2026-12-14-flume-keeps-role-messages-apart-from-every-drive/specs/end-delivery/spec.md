## MODIFIED Requirements

### Requirement: A batch to a recipient holds the deliveries of every store

A batch, an inbox and status SHALL give a recipient what each store that the host keeps owes it, the store of each drive it serves and its store of the host, each delivery with the drive of its store, `host` for the store of the host, and SHALL commit each hand-over and confirm in the store of its delivery, one commit for each store (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An end and a message in two stores

- **WHEN** over the fakes, a fix of an attached drive delivers its code end for `east/planner` while a message for `east/planner` is owed in the store of the host, and `flume inbox --recipient east/planner --confirm` runs
- **THEN** the answer gives the end with its drive and the message with `host`, the attached drive's store holds the end's hand-over and confirm, the store of the host holds the message's, and the next `flume inbox` gives nothing
