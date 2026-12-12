## ADDED Requirements

### Requirement: The managed layer's set table

The managed layer MAY give `[set]`, the set of tools that the host runs together with flume, as the configurer that installed them names it: `version`, the set's version, and `[set.tools]`, each tool of the set by its name, with its version. A configuration that gives no `[set]` SHALL read no set. Status SHALL give each value with its layer (`each-machine-tells-the-cloud-its-sets-version-and-each-tools`).

#### Scenario: A set and its tools

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` with `sluice = "0.125.0"` and `boom = "0.38.0"`
- **THEN** the host reads the set at `0.55.4` with `boom` at `0.38.0` and `sluice` at `0.125.0`, and status gives `set.version`, `set.tools.boom` and `set.tools.sluice`, each from `managed`

#### Scenario: A set with no tools named

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and no `[set.tools]`
- **THEN** the host reads the set at `0.55.4` with no tool named

#### Scenario: No set

- **WHEN** the managed layer gives no `[set]`
- **THEN** the host reads no set

### Requirement: A set table that does not read is refused

A `[set]` SHALL be refused naming its key, as any key of the managed layer that does not read is, where it gives a key it does not read, lacks `version`, gives a value that is not a string, gives a version that is not 1 to 64 characters of a digit and then letters, digits, `.`, `+`, `_` and `-`, names a tool other than in 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, or names more than 63 tools other than `flume`.

#### Scenario: A key the set does not read

- **WHEN** the managed layer gives `[set] channel = "beta"` beside its version
- **THEN** the configuration is refused naming `set.channel`

#### Scenario: A set with no version

- **WHEN** the managed layer gives `[set.tools] sluice = "0.125.0"` and no `[set] version`
- **THEN** the configuration is refused naming `[set] version`

#### Scenario: Versions and names that do not read

- **WHEN** the managed layer gives `[set] version = "v0.55.4"`, then a version of 65 characters, then a version of `55`, an integer, then `[set.tools]` naming `Sluice`, then naming `sluice` at `latest`
- **THEN** each is refused, naming `set.version` for the first three, `set.tools.Sluice` for the fourth and `set.tools.sluice` for the fifth

#### Scenario: Too many tools

- **WHEN** the managed layer's `[set.tools]` names 63 tools other than `flume`, and then 64
- **THEN** the first is read with its 63 tools, and the second is refused naming `[set.tools]`

### Requirement: The local layer sets no set table

A local layer that sets any key of `[set]` SHALL not be taken, as for any key outside the local layer's list (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: The local layer gives a set's version

- **WHEN** the managed layer gives `[set] version = "0.55.4"`, and the local layer gives `[set] version = "0.56.0"`
- **THEN** no key of the local layer is taken, the host reads the set at `0.55.4`, and status names `set.version`
