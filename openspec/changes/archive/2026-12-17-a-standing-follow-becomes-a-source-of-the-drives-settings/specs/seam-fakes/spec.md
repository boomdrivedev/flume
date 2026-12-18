## ADDED Requirements

### Requirement: The fake inbox keeps each drive's follows and logs each ask

The fake inbox SHALL keep each drive's last set of follows in memory, answer `Alike` to a set equal to the drive's kept set, taken as a set, and `Recorded` to any other, keeping it. A test SHALL script a drive's refusal, hold a drive's ask until the test lets it go, and read back each ask, its drive and its follows, in order.

#### Scenario: Recorded, alike and refused

- **WHEN** the unit test `the_fake_inbox_keeps_each_drives_follows` asks the fake inbox to keep one follow of `atlas`, the same follow again, scripts `atlas` to refuse with `held`, and asks a second follow
- **THEN** the answers are `Recorded`, `Alike` and the refusal `held`, the kept set of `atlas` is the first follow alone, and the log gives three asks naming `atlas` in order

#### Scenario: A held ask

- **WHEN** the same test holds `boreas`'s asks, asks to keep a follow of `boreas` on another thread, and then lets it go
- **THEN** the ask answers only after the test lets it go, and answers `Recorded`
