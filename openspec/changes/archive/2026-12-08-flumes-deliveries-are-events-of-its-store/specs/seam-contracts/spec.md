## ADDED Requirements

### Requirement: The drive store gives its host's delivery events after a number

The drive store seam SHALL give the events of version 4 that the host's copy of the store committed after a number, each with its number in the store's settled order, the numbers rising, or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL ask flume host for it (`a-reader-keeps-its-own-position`, `each-command-of-flume-asks-flume-host`).

#### Scenario: The drive store's delivery events over the fake and the profile

- **WHEN** the drive store scenario `delivery_events_after_a_number` commits a place's launch, two `v4.Delivery` events and a `v4.Handover`, and reads the delivery events after 0, then after the first delivery's number
- **THEN** the first read gives the three in order with rising numbers and no event of version 1, and the second gives the second delivery and the hand-over alone

#### Scenario: Through flume host's socket

- **WHEN** the unit test `a_deliveries_ask_gives_the_stores_delivery_events` commits a `v4.Delivery` to `local` through flume host's socket and asks `deliveries` naming `local` after 0
- **THEN** the answer gives the delivery with the number the store gave it, as the open store gives it

### Requirement: The claims of hand-overs in flight are a seam that flume host holds

`flume-seams` SHALL hold the claims seam: claim a delivery for a recipient, refused where a claim of it stands; read the claims that stand; mark a claim's send answered; and let go of a claim. flume host SHALL implement it in its memory, the socket's client SHALL ask flume host for each call, and the fakes SHALL hold their claims in memory (75; core.4).

#### Scenario: A claim through the seam

- **WHEN** the claims scenario `a_claim_stands_until_it_is_let_go` claims a delivery for `ops` twice, marks the first answered, reads the claims and lets go of it, over the fake and over flume host's socket
- **THEN** the second claim is refused, the read gives one claim answered, and after the let-go no claim stands

### Requirement: The type of a place's token and an end's recorded delivery

`flume-seams` SHALL hold `PlaceRecord::token`, and on each end whether its delivery is recorded, each written and read back by its round trip; an end SHALL hold no deliveries of an earlier form and no notice claim (43, C.7; core.4).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a place's record with a token and an end whose delivery is recorded, and reads each back
- **THEN** each reads as written

## REMOVED Requirements

### Requirement: The types of the host's deliveries and a place's token

**Reason**: No host keeps a deliveries document, and no release reads an end's deliveries of an earlier form. "The type of a place's token and an end's recorded delivery" holds the types that stand.
**Migration**: The release's notes name the host's reset.

### Requirement: A notice's claim says whether its send is unanswered

**Reason**: An end holds no notice claim. flume host holds each claim, as "The claims of hand-overs in flight are a seam that flume host holds" says.
**Migration**: None.
