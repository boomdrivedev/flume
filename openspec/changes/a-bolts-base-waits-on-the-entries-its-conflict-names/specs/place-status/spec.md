## ADDED Requirements

### Requirement: Status gives a base place's wait on the entries its conflict named

Status SHALL give a base place that waits on the entries its conflict
named its `contested`: what found the conflict, each entry by its id and
what submitted it, the branch whose queue holds them, the base's
revision tested against, and since when. Its `waits_on` SHALL be
`merge_queue`, never stalled for it, and the person's form SHALL say
`waits on #<id> (<from>), queued on <branch>, since <time>`. `contested`
SHALL be left out of every other place (56, 61, 130, 203).

#### Scenario: Waiting on an entry ahead

- **WHEN** `train--spring`'s submission conflicted with the waiting entry of `bolt/ahead` on `main`, six minutes pass, and status is asked
- **THEN** it gives `contested` naming the conflicting submission, the entry's id with `bolt/ahead`, `main` as the queue, the base's revision tested against and since when; `waits_on` `merge_queue`; no stall, and none delivered (56, 130, 203)

#### Scenario: The wait in the person's form

- **WHEN** the unit test `a_base_place_waiting_on_an_entry_in_the_persons_form` prints a base place whose `contested` names `#1205` from `bolt/x`, queued on `main`, since a time
- **THEN** it prints `waits on #1205 (bolt/x), queued on main, since` that time (56)

#### Scenario: Left out of other places

- **WHEN** status is asked of a change, and of a base place whose conflict named no entry
- **THEN** neither gives `contested` (61)

### Requirement: Status gives each fix's revision of the base

Status SHALL give each fix of a base place the base's revision it was
launched against as its `onto`, left out where none is held, and the
person's form SHALL count, beside the kind's bound, the fixes launched
against the revision of the newest fix (56, 61, 203).

#### Scenario: A fix's revision

- **WHEN** a forecast conflict at `c0ffee` launched `mend--spring-1`, status is asked, and the unit test `a_fix_landed_in_the_persons_form` prints it
- **THEN** the fix gives `onto` `c0ffee`, and the person's form gives `1 of 2 fixes at c0ffee` (56, 203)
