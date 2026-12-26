# Spec Delta

## ADDED Requirements

### Requirement: A place's folder holds its files alone

The store profile SHALL give each place one folder under `$XDG_STATE_HOME/flume/places/`, for its materials, the files of its runs, its parameters and the messages of its hooks, and SHALL keep no state of a place there. Each file SHALL be written whole and readable by the host's user alone (62, 128, C.7).

#### Scenario: Seam scenarios over the profile

- **WHEN** the test `the_store_profile_passes_the_store_scenarios` runs the store seam's scenarios against the profile over a scratch state directory
- **THEN** each passes

#### Scenario: A file of the folder

- **WHEN** the test `a_file_of_a_places_folder_is_written_whole_for_the_hosts_user_alone` writes a file in a place's folder
- **THEN** it stands whole with mode 0600

#### Scenario: A restart loses nothing

- **WHEN** the test `s12_a_restart_over_the_state_directory_loses_nothing` builds a second engine over the same state directory and stores while a stage works
- **THEN** it reads the place whole (S12, 77)

### Requirement: A removed place's folder goes whole and alone

Removing a place SHALL remove its folder with all that it holds, and SHALL reach nothing outside that folder.

#### Scenario: A removal

- **WHEN** the tests `a_removed_place_leaves_nothing_in_the_state_directory` and `a_removal_reaches_nothing_but_the_places_own_folder` remove a place
- **THEN** nothing of it stands in the state directory, and every other place's files stand as they were

## REMOVED Requirements

### Requirement: One document per place in the host's state directory

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's folder holds its files alone".

### Requirement: A place's document parsed once while its file stands

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's folder holds its files alone".

### Requirement: What is kept of the documents

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's folder holds its files alone".

### Requirement: A write reads the file itself

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's folder holds its files alone".

### Requirement: The host's own documents

**Reason**: They are events of the store of the host.

**Migration**: The requirement "The computer's own records are events of the store of the host" of host-store-schema.

### Requirement: A host document's version read from its opening bytes

**Reason**: They are events of the store of the host.

**Migration**: None: a version is read with its record.
