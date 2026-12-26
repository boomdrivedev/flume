# Spec Delta

## ADDED Requirements

### Requirement: A notice posted again is no hand-over

The first notice that covers a delivery SHALL be its one hand-over by `notice`, an event of the delivery's store. A notice posted again SHALL hand over nothing and be no event of any store. `flume host` SHALL hold in memory alone when a recipient's last notice was posted, how often again, and when its agent last ended a turn since (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: An end unread for a week

- **WHEN** the engine scenario `messages: a repeated notice writes nothing to a drive's store` leaves a fix's code end unread by `ops`, which waits, and settles each minute for a week of the fake clock
- **THEN** the fake store of the fix's drive holds one hand-over of the end to `ops`, status gives the end's last notice with the time of the last post, and once `ops`'s inbox reads the end flume host holds no times of its notices

#### Scenario: Two settles at a repeat

- **WHEN** the engine scenario `messages: two settles post one repeat` has two settles read one repeat due at once
- **THEN** one claims it and posts, and the other posts nothing

#### Scenario: A start of flume host

- **WHEN** the unit test `a_notice_is_due_after_twice_as_long_each_time` reads a noticed delivery with no times held
- **THEN** the next notice is due ten minutes after the hand-over the log holds

## REMOVED Requirements

### Requirement: A notice posted again hands nothing over

**Reason**: Its scenario of a kept document, or of a maker that is gone, is not so.

**Migration**: The requirement "A notice posted again is no hand-over".
