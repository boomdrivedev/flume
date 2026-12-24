# Spec Delta

## MODIFIED Requirements

### Requirement: A stream or a label in another table is refused naming its selector

`stream` or `label` in `[repositories."<repository>"]`,
`[repositories."<repository>".kinds.<kind>]` or `[kinds.<kind>]` SHALL refuse
the managed layer, and a local layer that gives one SHALL not be taken.
The words SHALL name the key and the selector that gives it, its match
and its value as TOML writes them; those tables keep the agents'
settings alone
(`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`).

#### Scenario: A kind's label

- **WHEN** the unit test `selectors_an_old_tables_stream_or_label_is_refused` reads a managed layer giving `[kinds.fix] label = "operation"`
- **THEN** the configuration is refused naming `kinds.fix.label` and the selector `[[selectors]]` with `match = { kind = "fix" }` and `label = "operation"`

#### Scenario: A repository's stream and its kind's

- **WHEN** the same test reads `[repositories."acme/acme"] stream = "work"`, and then `[repositories."acme/acme".kinds.fix] stream = "personal"`
- **THEN** the first is refused naming `repositories."acme/acme".stream` and the selector with `match = { repository = "acme/acme" }` and `stream = "work"`, and the second naming `repositories."acme/acme".kinds.fix.stream` and the selector with `match = { repository = "acme/acme", kind = "fix" }` and `stream = "personal"`

#### Scenario: A kind's settings beside them

- **WHEN** the same test reads `[kinds.fix.agents] model = "haiku"` and `[repositories."acme/acme".agents] keep_open = "2h"`, and no stream or label in either table
- **THEN** the configuration is read, a fix's agents taking `haiku` and every kind's in `acme/acme` `2h`

#### Scenario: An old key in the local layer

- **WHEN** the unit test `selectors_an_old_key_in_the_local_layer_is_not_taken` reads a local layer giving `[kinds.chore] stream = "nightly"` over a managed layer that reads
- **THEN** no key of the local layer is taken, and status names `kinds.chore.stream` and the selector with `match = { kind = "chore" }` and `stream = "nightly"`

### Requirement: The local layer's selectors are read over the managed layer's

The local layer MAY give `[[selectors]]`. A local selector's `stream`
and `label` SHALL each replace that of the managed selector of the same
`match`, and a local selector whose match no managed selector has SHALL
be added. Local selectors out of their form SHALL leave the local layer
not taken. A `[host] pin` of `selectors` SHALL pass over every local
selector, status naming each with its pin
(`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: A selector's key set locally

- **WHEN** the unit test `selectors_set_locally_by_match` reads a managed selector of `match = { kind = "fix" }` with `stream = "work"` and `label = "operation"`, and a local one of the same match with `stream = "personal"`
- **THEN** a fix is given `personal` from the local layer and `operation` from the managed one

#### Scenario: A selector added locally

- **WHEN** the same test reads a local selector of `match = { repository = "/r" }` with `stream = "nightly"` and `[streams.nightly] max_agents = 1`, over a managed layer with no selector of that match
- **THEN** the local layer is taken, and a chore of `/r` runs in `nightly`, from `host-repository`

#### Scenario: The selectors pinned

- **WHEN** the unit test `selectors_pinned` reads a managed layer pinning `"selectors"` with a selector of `match = { kind = "fix" }` and `stream = "work"`, and a local layer giving that selector `stream = "personal"` and `[streams.work] max_agents = 3`
- **THEN** `work`'s three agents are taken, the selector is passed over, a fix is given `work` from the managed layer, and status names the selector `{ kind = "fix" }` with the pin

#### Scenario: Local selectors at fault

- **WHEN** the same test reads a local layer giving two selectors of `match = { kind = "fix" }`, or one that gives no stream and no label
- **THEN** no key of the local layer is taken, status gives its fault naming the selector `{ kind = "fix" }`, and every command runs on the managed layer alone
