## ADDED Requirements

### Requirement: A confirmed end stays confirmed across a restart

An end that a recipient confirmed SHALL stay confirmed for that
recipient while a document of its place stands. No restart of flume
host, and no store of the place's drive that cannot be read, SHALL
record the end's delivery again, make it owed to that recipient again,
or send that recipient its notice again (43, 77; weir 101, 102).

#### Scenario: A restart while the drive's store cannot be read

- **WHEN** a fix launched for `ops` and `boomdrive` delivers its code end, each is handed it by notice and confirms it, flume host restarts, the first settle after the restart runs while the store of the place's drive cannot be read, and two settles run after the store can be read again
- **THEN** status gives code's end confirmed by `ops` and `boomdrive` under its one delivery key, the host's deliveries hold that delivery once with its two confirmations, the fake terminal records no second notice to either recipient, and flume's log names no delivery let go of and none recorded again
