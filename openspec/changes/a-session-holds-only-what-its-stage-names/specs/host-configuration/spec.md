# Spec Delta

## ADDED Requirements

### Requirement: The host says where a tool's plugin stands

The managed layer and the local layer MAY give `[plugins]`, a table of absolute paths by plugin name, the local layer's over the managed layer's name by name. A value that is no absolute path SHALL refuse every launch and start, naming the key. The Nix module's settings SHALL take the table and write it.

#### Scenario: A table read

- **WHEN** the managed file gives `[plugins] queue = "/opt/queue"` and the local file `[plugins] queue = "/home/a/queue"`
- **THEN** the plugin `queue` stands at `/home/a/queue`

#### Scenario: A relative path

- **WHEN** a layer gives `[plugins] queue = "queue"`
- **THEN** every launch and start is refused naming `plugins.queue`

### Requirement: The host's servers key stands in agents alone

`servers` SHALL be a key of the host's `[agents]` and of no other table: one in a stream's, a repository's or a kind's table SHALL refuse the configuration naming the table.

#### Scenario: In a kind's table

- **WHEN** the host gives `[kinds.fix.agents] servers = "account"`
- **THEN** every launch and start is refused naming `kinds.fix.agents`, `servers` and `[agents]`
