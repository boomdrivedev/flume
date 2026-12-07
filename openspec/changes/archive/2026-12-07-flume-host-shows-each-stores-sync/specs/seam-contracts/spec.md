## ADDED Requirements

### Requirement: The drive store gives its sync

The drive store seam SHALL give its store's sync, read with no call to the network: none, where the store has no backend and nothing of it leaves the host; or the cloud's, with whether its socket to the cloud is open, how many of its events wait to go, its sync's last error with its words and when it happened, and the cloud's refusal that stops its asks for a sync token. A store that cannot give its sync SHALL say why. The seam SHALL name no tool.

#### Scenario: A store with no backend

- **WHEN** the drive store scenario `a store with no backend syncs with nothing` reads the sync of the store that its harness opens with no backend, before and after a commit, against the fake drive store and against the LiveStore profile
- **THEN** each read gives none
