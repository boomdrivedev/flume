# registered-repositories Specification

## Purpose
The repositories registered to each drive that the cloud sends `flume host` as `v3.DriveRepositories`, kept in the account's `host.toml` beside its drives so that every tool of the host reads them: when flume host writes them, in what form, what it leaves alone, and what it says.

## Requirements

### Requirement: A drive's registered repositories are kept in its account's host.toml

At each `v3.DriveRepositories` on an account's socket for a drive that the account's `host.toml` names, `flume host` SHALL write that file where the drive's registered repositories in it differ from the message's: the message's names, each once and sorted, every other key as written. Else it SHALL write nothing, and no other file (`a-connected-host-clones-each-repository-registered-to-its-drives`; `flume-host-attach-writes-only-host-toml`).

#### Scenario: A repository picked on the page

- **WHEN** an account's `host.toml`, written by an attach, names `atlas` and `boreas` and holds a tool's own key, a second account's `host.toml` is beside it, and the account's socket reads `v3.DriveRepositories` naming `atlas` with `madswan/tools`, `madswan/atlas` and `madswan/tools`
- **THEN** the account's `host.toml` gives `atlas` the registered repositories `madswan/atlas` and `madswan/tools`, its drives, host, account, origin and tool's key are as they were, the second account's file is unchanged, and no other file under the scratch host's folders is written

#### Scenario: A repository leaves a drive

- **WHEN** the account's `host.toml` gives `atlas` `madswan/atlas` and `madswan/tools` and gives `boreas` `madswan/web`, and the socket reads `v3.DriveRepositories` naming `atlas` with `madswan/atlas` alone
- **THEN** the file gives `atlas` `madswan/atlas` alone, and gives `boreas` `madswan/web` as before

#### Scenario: A drive with no repository

- **WHEN** the socket reads `v3.DriveRepositories` naming `boreas` with no repository
- **THEN** the file gives `boreas` an empty list of registered repositories

#### Scenario: Repositories alike

- **WHEN** the file gives `atlas` `madswan/atlas` and `madswan/tools`, and the socket reads `v3.DriveRepositories` naming `atlas` with `madswan/tools` and `madswan/atlas`
- **THEN** the file is not written, and its modification time is unchanged

### Requirement: The registered repositories are one table of host.toml that every tool reads

`host.toml` SHALL hold the registered repositories in `registered_repositories`, a top-level table after weir's keys with one key for each drive's id, each the array of that drive's `<owner>/<name>`. A drive with no key there is one whose repositories the cloud has not sent. weir's attachment crate SHALL read the file as before, holding the table as a tool's own key, so each tool reads it (`each-key-of-host-toml-names-what-it-holds`).

#### Scenario: Read by weir's attachment crate

- **WHEN** an account's `host.toml` names `atlas` and `boreas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `madswan/atlas`
- **THEN** weir's attachment crate reads the file with no refusal, its drives `atlas` and `boreas` as before, and its tools' own keys hold `registered_repositories` with the key of `atlas`'s id, whose value is the array `["madswan/atlas"]`, and no key for `boreas`

### Requirement: Registered repositories are kept only for a drive that host.toml names

A `v3.DriveRepositories` naming a drive that the account's `host.toml` does not name SHALL be kept nowhere. `flume host` SHALL say one line naming the account and the drive, and the socket SHALL stay open (`flume-host-keeps-only-the-repositories-its-drives-name`).

#### Scenario: A drive the file does not name

- **WHEN** an account's `host.toml` names `atlas` alone, and its socket reads `v3.DriveRepositories` naming `drv-x` with `madswan/tools`
- **THEN** the file is unchanged, one line names the account and `drv-x`, and the socket stays open

### Requirement: A write that fails is said and stops nothing

Where the registered repositories of a drive cannot be written, `flume host` SHALL say one line for each connection naming the account, the drive and why, and the socket SHALL stay open, its capacity sent at each change as before (`no-drive-delays-another-drives-work`).

#### Scenario: A folder that takes no file

- **WHEN** an account's folder takes no file, and its socket reads `v3.DriveRepositories` naming `atlas` twice with `madswan/tools`, and then the host's room changes
- **THEN** one line names the account, `atlas` and why, the file is unchanged, the socket stays open, and the stand-in reads one more `v1.Capacity`

### Requirement: flume host's own write of the registered repositories opens no refused socket again

A write of an account's `host.toml` that `flume host` made for a `v3.DriveRepositories` SHALL not count as the file written again: an account's socket that a refusal stopped after that write SHALL stay stopped until something other than `flume host` writes the file, or `flume host` starts again.

#### Scenario: A refusal after the repositories were kept

- **WHEN** a stand-in cloud sends `v3.DriveRepositories` that changes the account's `host.toml`, and then closes the socket with `1008`
- **THEN** through settles over 10 minutes no other open of that account is tried
