## MODIFIED Requirements

### Requirement: A pool's strategy and threshold in the configuration

The host's configuration SHALL read a pool's `strategy`, `fill-first`,
`least-busy` or `most-left`, and its optional `threshold`, a whole
number from 1 to 100, in the managed layer alone, and an account's
`name`, `program`, `env`, `agents` and `usage`, kept as written and
given among the values as `<set>`; it SHALL refuse an empty `usage`,
every word an account does not hold, naming the account and the key, and
any other value of the pool's keys, naming the key (144, 184, 185, C.7).

#### Scenario: A most-left pool

- **WHEN** the configuration gives `[pools.work] strategy = "most-left"`, `threshold = 85`, an account `{ name = "work-1", program = "claude" }` and an account `{ name = "work-2", program = "claude", usage = "~/.local/state/usage/work-2.json" }`
- **THEN** the pool reads most-left with a threshold of 85, work-1 names no `usage`, and work-2 its `usage` as written (184, C.7)

#### Scenario: C.7's example

- **WHEN** the configuration is C.7's example, its accounts of `work` naming no reading
- **THEN** each of work-1 and work-2 reads, and `work` reads fill-first with a threshold of 100 (185, C.7)

#### Scenario: An account naming usage

- **WHEN** the configuration gives an account `{ name = "work-1", program = "claude", usage = "~/.local/state/usage/work-1.json" }`; then `usage = ""`; then `usage = 7`
- **THEN** the first reads, the configuration's values giving `pools.work.accounts[0].usage` as `<set>` and never the path; the second is refused as `[pools.work.accounts[0]] usage is empty`, and the third as `[pools.work.accounts[0]] usage is not a string` (184, C.7)

#### Scenario: Values that refuse

- **WHEN** a pool gives `threshold = 0`, then `101`, then `"90%"`, or `strategy = "round-robin"`
- **THEN** every launch and start is refused naming the key, and the strategy's words name fill-first, least-busy and most-left (4, C.7)

## ADDED Requirements

### Requirement: The host's reading in its form

The real host SHALL read the host's reading of an account from the file
at its path as one JSON object: `read_at` and each window's `resets_at`
RFC 3339 times with their offset, each window's `name`, and its `used`
a number from 0 to 100 kept in hundredths; every key the form does not
know ignored, and it SHALL write nothing. A file missing or not in the
form SHALL be no reading, its words naming the key and no path (184).

#### Scenario: The form read

- **WHEN** the file gives `read_at` `2026-11-05T14:02:11Z`, a key `login`, a `5-hour` window 42 used resetting at `2026-11-05T17:00:00Z` with a key `kind`, and a `7-day` window 71.5 used with no `resets_at`
- **THEN** the reading is read at that time with windows of 4200 and 7150 hundredths, the second with no reset, and `login` and `kind` ignored (184)

#### Scenario: A reader's form

- **WHEN** the file gives a `7-day` window `used` 100.0 resetting at `2026-12-20T05:00:00.091491+00:00`, and a `5-hour` window `used` 0
- **THEN** the reading gives 10000 and 0 hundredths, the reset read to its whole second (184)

#### Scenario: Not in the form

- **WHEN** the file is missing, is not JSON, names no `read_at` or no `windows`, gives a time with no offset, or a window whose `used` is past 100, below 0 or a string
- **THEN** there is no reading, its words `the file is missing`, or naming the key or the window by its place in the list, and no path (184)
