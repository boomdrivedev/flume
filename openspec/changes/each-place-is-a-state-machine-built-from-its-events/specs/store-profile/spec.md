## REMOVED Requirements

### Requirement: One document per place in the host's state directory

**Reason**: A place's state is built from its events in flume's store, and the store profile keeps no document of it.

**Migration**: "Each place's own folder by its id in the store" keeps a place's folder. `place-machine`'s "A place's state is built from its events" holds where its state is.

## ADDED Requirements

### Requirement: Each place's own folder by its id in the store

The store profile SHALL keep each place's own folder at `$XDG_STATE_HOME/flume/places/<id>/`, by the place's id in flume's store, readable by the host's user alone, and each material at `materials/<sha256>` in it, written beside and renamed over, refused where the bytes do not give the digest. It SHALL remove the folder once the place is removed from flume's tables, and SHALL keep no document of a place's state.

#### Scenario: A material written and read

- **WHEN** the store seam's scenarios write a place's material over the profile on a scratch state directory, read it by its digest, and write it again
- **THEN** the folder holds `materials/<sha256>` readable by the host's user alone, the read gives its bytes, the second write changes nothing, and `places/` holds no `.json` document
