## MODIFIED Requirements

### Requirement: A pool's strategy and threshold in the configuration

The host's configuration SHALL read a pool's `strategy`, `fill-first`,
`least-busy` or `most-left`, and its optional `threshold`, a whole
number from 1 to 100, each in the managed layer alone, and an account's
`name`, `program`, `env` and `agents` alone; it SHALL refuse an
account's `usage` as every word an account does not hold, naming the
account and the key, with no alias kept, and any other value of the
pool's keys, naming the key (144, 184, 185, C.7; record 0062).

#### Scenario: A most-left pool

- **WHEN** the configuration gives `[pools.work] strategy = "most-left"`, `threshold = 85`, and an account `{ name = "work-1", program = "claude" }`
- **THEN** the pool reads most-left with a threshold of 85, and work-1 names no reading (184, C.7)

#### Scenario: C.7's example

- **WHEN** the configuration is C.7's example, its accounts of `work` naming no reading
- **THEN** each of work-1 and work-2 reads, and `work` reads fill-first with a threshold of 100 (185, C.7)

#### Scenario: An account naming usage

- **WHEN** the configuration gives an account `{ name = "work-1", program = "claude", usage = "~/.local/state/usage/work-1.json" }`
- **THEN** every launch and start is refused naming `[pools.work.accounts[0]]` and `usage` as no word of an account (184, C.7; record 0062)

#### Scenario: Values that refuse

- **WHEN** a pool gives `threshold = 0`, then `101`, then `"90%"`, or `strategy = "round-robin"`
- **THEN** every launch and start is refused naming the key, and the strategy's words name fill-first, least-busy and most-left (4, C.7)
