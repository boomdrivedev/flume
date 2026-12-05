## ADDED Requirements

### Requirement: A document stands while it is kept, whether or not flume's store reads its place

A host's let-go of the gone SHALL read whether a document of a place
stands from the documents as the store seam keeps them, never through
their join with flume's store. A document SHALL stand while it is kept,
whether or not the store of its drive can be read or holds its place.
A done delivery SHALL be a standing place's while a standing document
holds the token that its key names (43, 62; weir 107, I9).

#### Scenario: A drive's store that cannot be read

- **WHEN** the unit test `a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept` holds a document of a place, token `0a1b2c3d`, whose delivery `ops` confirmed, while the store of the place's drive cannot be read, and lets go of the gone twice; then removes the document and lets go of the gone again
- **THEN** the delivery stays recorded after both let-gos, and flume's log names nothing let go of; once the document is removed, the next let-go lets go of the delivery, and flume's log names it with `ops` and `no document of its place stands`

#### Scenario: A document whose place flume's store does not hold

- **WHEN** the unit test `a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept` holds a document of a place, token `0a1b2c3d`, whose delivery `ops` confirmed, while the store of the place's drive can be read and holds no launch of the place, and lets go of the gone
- **THEN** the delivery stays recorded, and flume's log names nothing let go of
