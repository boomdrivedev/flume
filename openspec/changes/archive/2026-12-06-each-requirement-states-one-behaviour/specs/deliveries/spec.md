## ADDED Requirements

### Requirement: An end's delivery is let go of only once no document of its place stands

flume SHALL let go of an end's delivery only once each reader it names
has its position at or past the delivery's number, none of them is a
reader with storage of its own, and no document of its place stands: by
the act that removes the place's last document, or by a host's settle
that reads no document of its place in two reads of every place, the
second begun once the first ended (43, 62; weir I9).

#### Scenario: Kept until each recipient confirms

- **WHEN** a fix for `ops` and `boomdrive` lands, both confirm its code end and `ops` its landing, and the host is settled and tidied again and again
- **THEN** the tidied document stays owed to `boomdrive`, both deliveries stay recorded and status names each key, code's delivered to both and the landing owed to `boomdrive`, no second notice goes to `ops`, and nothing is let go of until `boomdrive` confirms the landing, whereupon the next settle removes the document and lets go of both

#### Scenario: A document a tidy moves while every place is read

- **WHEN** a host's let-go of the gone reads every place, and between its listing and its reads a tidy writes the document it keeps for the place's owed ends and removes the place's own, whose done delivery the host's deliveries hold
- **THEN** the delivery is kept; once no document of the place stands, the next let-go lets go of it

#### Scenario: A delivery that names a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix for `ops` and `runner` lands, `ops` confirms its landing, and the host is settled and tidied
- **THEN** the place's documents are removed, both deliveries stay in the host's deliveries, and `flume inbox --recipient runner --after 0` gives both

### Requirement: A tidy removes a place's own document only once the document kept for its owed ends stands

A tidy SHALL remove a place's own document only once the document kept
for its owed ends stands, and otherwise SHALL keep it, flume's log saying
why, for the next settle to tidy again (43, 62; weir I9).

#### Scenario: A kept document not written

- **WHEN** a fix for `ops` lands while no pane holds `ops` and the document kept for its ends cannot be written
- **THEN** the place's own document stays, status giving its ends owed to `ops` with their keys and flume's log saying why, and the next settle writes the document kept, owed to `ops`, and removes the place's own

## REMOVED Requirements

### Requirement: A place's deliveries are let go of only once no document of it stands

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "An end's delivery is let go of only once no document of its place stands" and "A tidy removes a place's own document only once the document kept for its owed ends stands" state it whole, each with the scenarios that prove it, every scenario under its own name.
