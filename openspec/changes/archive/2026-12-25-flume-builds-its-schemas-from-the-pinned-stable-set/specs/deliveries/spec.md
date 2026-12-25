# Spec Delta

## MODIFIED Requirements

### Requirement: Status names only a recorded delivery key

Status, the inbox and a wait SHALL give an end's `delivery`, the key a
recipient confirms it by, only where the store of its place's drive
holds the end's delivery under it, and none while none is held; an end
with a recipient whose delivery is not held SHALL read pending for each
of its recipients with no key and no expiry (43, 56; weir 101, 102).

#### Scenario: A delivery not yet recorded

- **WHEN** a fix's code delivers for `ops` while the fake store of its drive speaks every version but 4, and status is asked
- **THEN** code's end is pending for `ops` with no `delivery` and no `expires_at`; once the store speaks version 4 and the place's next write commits the end's delivery, status names its key, and `ops` confirming that key is taken
