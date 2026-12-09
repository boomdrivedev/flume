## MODIFIED Requirements

### Requirement: Status gives every end expired on the host

Status SHALL give, for the host, each end expired for a recipient, of
every place and every tidied document, with its place, its key, its
delivery's key and drive, the recipient, whether its name is known and
when it expired, reading each store's delivery events once for the ask,
and the person's form SHALL print each (43, 56; weir 104, 106; core.15).

#### Scenario: Two expired ends

- **WHEN** two tidied fixes' landings are pending for `bomdrive` past the host's span, and status is asked of the host
- **THEN** the JSON form's `expired` gives both, each naming `bomdrive`, `known` false, its place, its delivery's key and its drive, and the person's form prints a line for each saying `never confirmed`

### Requirement: Status gives each end's delivery and where it stands for each recipient

Status SHALL give each end with its delivery's key, drive, number and
expiry, its hand-overs, and per recipient whether it is owed, expired,
delivered by its position in that store with when the position passed
it, or keeping its own position, and whether its name is known (43, 56,
129, 130, 132).

#### Scenario: A stalled place with a pending end

- **WHEN** status is asked of a place stalled on a retry of construct whose end was handed to `ops` by notice and confirmed by it, and is owed to `madswan/planner`
- **THEN** the answer gives the move, since when, stalled, the end's drive and number, its hand-over to `ops` with when, its delivery to `ops` by `ops`'s position with when, and owed to `madswan/planner`, a name never confirmed under
