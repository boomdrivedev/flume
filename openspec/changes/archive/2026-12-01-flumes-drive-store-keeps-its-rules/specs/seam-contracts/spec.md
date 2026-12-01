## MODIFIED Requirements

### Requirement: One interface per seam

There SHALL be exactly one interface for each of the nine seams of
Part B: the place (78 to 83), the kinds (84, 85), the change (86, 87,
127), the agent (88 to 93, 115, 116, 121, 134, 135), the terminal (94
to 98, 122, 136 to 139, 187), the merge queue (99, 101, 117, 125, 126,
133), the store (102 to 104, 128), the window (188, 189) and the drive
store. Each SHALL offer the operations its section names and no
operation of the core's, and no interface SHALL name a tool.

#### Scenario: Each seam's operations

- **WHEN** each seam's scenarios run against its fake
- **THEN** each operation its section of Part B names is exercised, and each scenario cites the clause of its operation

#### Scenario: No tool named outside a profile

- **WHEN** the seams', core's, fakes', suite's and commands' sources are searched for `wt`, `worktrunk`, `openspec`, `claude`, `herdr`, `sluice`, `ghostty` and `osascript` as words
- **THEN** none is found outside a `profiles` directory
