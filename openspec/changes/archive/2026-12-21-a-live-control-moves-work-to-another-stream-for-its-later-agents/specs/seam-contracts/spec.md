## MODIFIED Requirements

### Requirement: The drive store gives its live controls

The drive store seam SHALL give each live control that its store holds, in the store's settled order, each with its id, its act and its time, and each answer of it with whether it was done, its words, its host and its time; or why the controls cannot be read. A live control SHALL change no place that it gives, but a move's first answer, where done, SHALL give its place the move's stream, its launch keeping its own. It SHALL name no tool.

#### Scenario: A control and its answers read back

- **WHEN** the drive store scenario `a_control_and_its_answers` commits a place's `v3.PlaceLaunched` in `work`, a `move` of it to `personal` and the move's answer not done naming `hst-a`, then a second `move` of it to `personal` and that move's answer done naming `hst-a`, then that move's answer not done naming `hst-b`
- **THEN** after the first move and after its answer, `places` gives the place in `work`, as its launch made it; after the second move's answer, the controls give it answered done by `hst-a` alone, and `places` gives the place the stream `personal`, its launch's stream `work`; and the last commit takes nothing
