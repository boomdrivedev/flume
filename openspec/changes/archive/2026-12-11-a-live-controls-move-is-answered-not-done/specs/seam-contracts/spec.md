## MODIFIED Requirements

### Requirement: The drive store gives its live controls

The drive store seam SHALL give each live control that its store holds, in the store's settled order, each with its id, its act and its time, and each answer of it with whether it was done, its words, its host and its time; or why the controls cannot be read. A live control SHALL change no place that it gives. It SHALL name no tool.

#### Scenario: A control and its answers read back

- **WHEN** the drive store scenarios commit a place's `v3.PlaceLaunched` in `work`, a `move` of it to `personal`, and then the move's answer not done naming `hst-a`
- **THEN** after the move, the controls give it with no answer; after its answer, the controls give it answered not done by `hst-a`; and `places` gives the place as its launch made it, in `work`, throughout
