# Spec Delta

## ADDED Requirements

### Requirement: flume host arms every live start's watch when it starts

When flume host starts, after a reboot too, it SHALL arm the watch of each start whose record holds no exit, in every place, before its first settle, so that first settle hears each exit it missed and closes each such start as its state names. No process recorded before a reboot SHALL keep a start living, whatever its terminal brought back (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A restart after a reboot

- **WHEN** the unit test `flume_host_arms_each_live_start_before_its_first_settle` starts the resident over a core holding two begun starts, one whose fake terminal agent ended while flume host was down and one that still runs
- **THEN** both watches are armed before the first settle, which closes the first start lost and leaves the second begun

### Requirement: An exit heard wakes a settle

flume host SHALL settle within a second of a watch's wake, whatever it last heard of its merge queue; exits heard together, and while a settle runs, SHALL make one settle after it. Its minute settle SHALL read what each watch heard, and ask no agent and no process whether it lives (`an-agent-lives-until-its-machine-sends-its-exit`, `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: An exit heard

- **WHEN** the unit test `an_exit_heard_settles_within_a_second` runs the resident over a paused clock and calls a watch's wake thirty seconds after its first settle, then calls three wakes at once
- **THEN** it settles within a second of the first wake and once more for the three, and settles nothing else until a minute after its last settle

#### Scenario: An exit heard while a change gathers

- **WHEN** the unit test `an_exit_heard_while_a_change_gathers_settles_within_a_second` runs the resident over a paused clock, hears a change of its merge queue thirty seconds after its first settle, and calls a watch's wake a tenth of a second later
- **THEN** it settles within a second of the wake, before the change's two seconds of gathering end, and settles nothing more for the change

#### Scenario: An exit heard while a moved follow gathers

- **WHEN** the unit test `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` runs the resident over a paused clock, a place's settle beside the watch moves what it follows thirty seconds after its first settle, and a watch's wake is called a tenth of a second later
- **THEN** it settles within a second of the wake, before the move's two seconds of gathering end, and settles nothing more for the move

## MODIFIED Requirements

### Requirement: flume host keeps watch over the host

`flume host`, flume's resident, SHALL settle the places where something
is pending as a watch's settle does, at once, again at each change its
merge queue's subscription hears and at each exit a start's watch
hears, and again a minute after its last settle where it heard none;
changes heard together, and while a settle runs, SHALL make one settle
after it (208, 225; record 0082; core.13).

#### Scenario: A minute with nothing heard

- **WHEN** the resident runs over a paused clock and hears no change for four minutes
- **THEN** it settled at once and then once each minute

#### Scenario: A change heard

- **WHEN** the resident hears a change thirty seconds after its first settle
- **THEN** it settles two seconds later, settles nothing in the minute after that settle, and settles once that minute ends

#### Scenario: Many changes heard together

- **WHEN** twenty changes are heard at once and one more while the settle they began waits
- **THEN** they make two settles, and nothing more settles with nothing heard since

#### Scenario: A stop

- **WHEN** the resident is stopped
- **THEN** it ends within a second, its subscription and every watch it armed with it
