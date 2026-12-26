# Spec Delta

## ADDED Requirements

### Requirement: The fakes stop flume host beside an act

The fakes SHALL stop flume host, in a test, before the event of an act is written, before the act runs and before its end is written, and SHALL start it again over the same stores, each kind of act alike.

#### Scenario: Each stop

- **WHEN** the engine scenario "stops: each act of a place that a stop of flume host cuts off is looked at when it comes back, done once, or again where a repeat changes nothing, and leaves the place as the act with no stop does" stops flume host at each of the three
- **THEN** the fakes count how often the outside had the act done

## MODIFIED Requirements

### Requirement: The fakes script streams, pools, spent accounts and unsettled starts

The fake host SHALL script streams, pools and their accounts; the fake agent a usage limit with or without a reset and a start that began without its settings; and the fake store of the host the host's own records; each passing its seam's scenarios, and no fake SHALL reach a real account or configuration directory (106).

#### Scenario: A scripted usage limit

- **WHEN** a test scripts the fake agent's start to stop at a usage limit resetting at 15:00
- **THEN** the core records its account spent until 15:00 and the fake's log shows the `spent` reading (146, 151)

### Requirement: The fakes keep the host's watch and settle nothing

The fake store of the host SHALL hold the host's watch as any record, so a test makes flume watched by settling with a bound and lets the watch lapse by the fake clock; the fake terminal SHALL settle nothing and answer nothing of a watch, and SHALL log the clues show gives it, the line's short form among them (106, 122, 139, 208).

#### Scenario: A watch the clock lets lapse

- **WHEN** a test settles every place with a bound of thirty seconds and moves the fake clock past a minute
- **THEN** the engine reads attended, and reads unattended again after the test's next settle with a bound (119, 208)

#### Scenario: Show's clues in the log

- **WHEN** a settle shows a place's clues to the fake terminal
- **THEN** its log names the place, its stage and state, its line's short form and its base's count (139)

## REMOVED Requirements

### Requirement: The fake store moves a document while it reads every place, and refuses one place's write

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "The fakes stop flume host beside an act".
