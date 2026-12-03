## MODIFIED Requirements

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store, through weir-resident's opening of a tool's store, and every other process SHALL reach it only through flume host's socket, by its `read` ask (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`). The held state SHALL stay the one record that flume reads.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

### Requirement: flume host brings the store into line at each change it learns of

flume host SHALL bring the store into line once its store is open at its start, after each watch's settle, at each event in flume's state folder and at each `read` ask, one at a time. Each commit refused SHALL be said in a line of its own of flume host's, naming its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves, and `flume store` is asked
- **THEN** the store holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not
