# host-selectors Specification

## Purpose
The host's one table of selectors, which gives each place its stream and
its label: its form and its refusals, how a selector matches a
repository, the one order the selectors are read in, the local layer's
selectors, and the selector status names
(`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`).

## Requirements

### Requirement: The host holds its selectors in one table

The host's configuration SHALL hold its selectors in one table,
`[[selectors]]`. Each selector SHALL have a `match` on `repository`, on
`kind` or on both, and give a `stream`, a `label` or both, a label one
word of letters, digits, `-` and `_`. A selector's `match` SHALL set its
place in the order, and its place in the file SHALL not (`selector`,
`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`).

#### Scenario: Three selectors read

- **WHEN** the unit test `selectors_three_read` reads a managed layer giving a selector of `match = { repository = "boomdrivedev/blueprints", kind = "research" }` with `stream = "boomdrive-talks"`, one of `match = { kind = "fix" }` with `label = "operation"`, and one of `match = { repository = "boomdrivedev/blueprints" }` with `stream = "boomdrive"`
- **THEN** the host reads three selectors, each with its match and what it gives, and a research place of `boomdrivedev/blueprints` is given `boomdrive-talks`, from `host-repository-kind`

#### Scenario: No selectors

- **WHEN** the same test reads a managed layer giving no `selectors`
- **THEN** the host holds no selector, and gives no place a stream or a label

### Requirement: A selector out of its form is refused naming it

flume SHALL refuse the configuration where `selectors` is no list of
tables, two selectors have one `match`, a repository's leading `~` read
as the home, a `match` is missing, empty or holds a key but `repository`
and `kind`, a selector gives no stream and no label or holds a key but
`match`, `stream` and `label`, or a value is out of its form. Its words
SHALL name the selector by its match, as TOML writes it
(`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`).

#### Scenario: Two selectors of one match

- **WHEN** the unit test `selectors_out_of_their_form_are_refused` reads a managed layer giving two selectors of `match = { kind = "fix" }`, one with `stream = "work"` and one with `label = "operation"`
- **THEN** the configuration is refused naming the selector `{ kind = "fix" }` and that two selectors have its match

#### Scenario: One folder written two ways

- **WHEN** the same test reads two selectors, one of `match = { repository = "~/Code/acme" }` and one of `match = { repository = "<home>/Code/acme" }`
- **THEN** the configuration is refused naming the selector `{ repository = "~/Code/acme" }` and that two selectors have its match

#### Scenario: An empty match, or none

- **WHEN** the same test reads a selector of `match = {}` with `stream = "work"`, and then one giving `stream = "work"` and no `match`
- **THEN** each is refused naming `selectors` and that a selector matches a repository, a kind or both

#### Scenario: A selector that gives nothing

- **WHEN** the same test reads a selector of `match = { kind = "fix" }` giving neither `stream` nor `label`
- **THEN** the configuration is refused naming the selector `{ kind = "fix" }` and that it gives no stream and no label

#### Scenario: A key a selector does not read

- **WHEN** the same test reads a selector of `match = { kind = "fix" }` with `stream = "work"` and `priority = 3`, and then one of `match = { kind = "fix", stage = "code" }` with `stream = "work"`
- **THEN** the first is refused naming the selector `{ kind = "fix" }` and `priority`, and the second naming its match and `stage`

#### Scenario: Values out of their form

- **WHEN** the same test reads `selectors = "work"`, a selector of `match = { kind = 3 }`, and a selector of `match = { kind = "fix" }` with `label = "two words"`
- **THEN** the first is refused naming `selectors` and that it is a list of tables, the second naming `match`'s `kind`, and the third naming the selector `{ kind = "fix" }` and its `label`, and that a label is one word of letters, digits, `-` and `_`

### Requirement: The selectors give a stream and a label in one order

For a place, the host SHALL give the first selector in this order that
gives what is asked: the selector for its repository and kind, then for
its kind, then for its repository. Its stream and its label SHALL each
be taken so, from the same selectors in the same order, each with the
selector that gave it
(`the-hosts-selectors-give-a-places-stream-and-label-in-one-order`,
`flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone`).

#### Scenario: The kind's selector before the repository's

- **WHEN** the unit test `selectors_in_one_order` reads selectors of `match = { repository = "/r" }` with `stream = "work"` and `label = "planning"`, of `match = { kind = "chore" }` with `stream = "personal"` and `label = "operation"`, and of `match = { repository = "/r", kind = "fix" }` with `label = "construction"`
- **THEN** a chore of `/r` is given `personal` and `operation`, each from `host-kind`; a fix of `/r` `work` from `host-repository` and `construction` from `host-repository-kind`; and a deploy of `/r` `work` and `planning`, each from `host-repository`

#### Scenario: A selector that gives a label alone

- **WHEN** the same test reads only the selector of `match = { repository = "/r", kind = "fix" }` with `label = "construction"`
- **THEN** a fix of `/r` is given the label `construction` and no stream, so its stream is the next step's of the stream's order

#### Scenario: The order is the match's, not the file's

- **WHEN** the same test reads the three selectors of the first scenario written in the opposite order
- **THEN** each place is given what the first scenario gives it

### Requirement: A selector names a repository by its address, else its folder

A selector's `repository` SHALL match a place's repository by its
address, `<owner>/<name>` as its clone's `origin` gives it on its forge,
exactly, with no star; else by its folder, a leading `~` the home.
Where any selector names the repository's address, no selector naming
its folder SHALL match it
(`each-place-runs-in-one-stream-that-the-host-declares`).

#### Scenario: The address's selector

- **WHEN** the unit test `selectors_by_address_else_by_folder` reads a selector of `match = { repository = "acme/acme" }` with `stream = "work"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix of `/r` is given `work`, from `host-repository`

#### Scenario: A repository with no address

- **WHEN** the same test reads selectors of `match = { repository = "/r" }` with `stream = "work"` and of `match = { repository = "acme/acme" }` with `stream = "personal"`, and the repository at `/r` has no address
- **THEN** a fix of `/r` is given `work`

#### Scenario: A folder's selector where none names the address

- **WHEN** the same test reads a selector of `match = { repository = "~/Code/acme" }` with `stream = "work"`, and the repository in `~/Code/acme` has the address `acme/acme`
- **THEN** a fix of it is given `work`, so a file written by folder reads as it did

#### Scenario: The address's selectors over the folder's

- **WHEN** the same test reads a selector of `match = { repository = "acme/acme" }` with `stream = "work"` and one of `match = { repository = "/r", kind = "fix" }` with `stream = "personal"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix of `/r` is given `work`, from `host-repository`, the folder's selector not read

#### Scenario: Matched exactly

- **WHEN** the unit test `selectors_matched_exactly` reads selectors of `match = { repository = "Acme/acme" }` with `stream = "work"` and of `match = { repository = "acme/*" }` with `stream = "personal"`, and the repository at `/r` has the address `acme/acme`
- **THEN** a fix of `/r` is given no stream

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

### Requirement: Status names the selector that gave a stream or a label

Status SHALL give a place's stream and its label each with where it came
from and, where a selector gave it, the selector's match as written, in
the JSON form as `selector` and in the person's form. The stream SHALL
keep the selector of its launch, and the label give that of its reading
now. Status SHALL give each selector's `stream` and `label` with its
layer, the selector named by its match
(`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: A place's stream and label in status

- **WHEN** the engine scenario `status_names_each_selector` gives selectors of `match = { repository = "/r", kind = "research" }` with `stream = "talks"` and of `match = { kind = "research" }` with `label = "inception"`, and status is asked of a research place of `/r`
- **THEN** the JSON form gives its stream `talks` from `host-repository-kind` with `selector` `{ "repository": "/r", "kind": "research" }`, and its label `inception` from `host-kind` with `selector` `{ "kind": "research" }`; and the unit test `a_places_stream_and_label_name_their_selectors` gives the person's form's line of its stream as `stream talks (from the selector { repository = "/r", kind = "research" }), label inception (from the selector { kind = "research" })`, then its intent

#### Scenario: A selector edited after the launch

- **WHEN** the same scenario edits the selectors to give research `stream = "work"` and `label = "planning"` by `match = { repository = "/r" }`, and status is asked again
- **THEN** the place's stream is still `talks` with its launch's selector, and its label `planning` from `host-repository` with `selector` `{ "repository": "/r" }`

#### Scenario: A stream or a label no selector gave

- **WHEN** status is asked of a place launched with `--stream work` whose kind declares the label `operation` and no selector gives it one
- **THEN** its stream is `work` from `launch` and its label `operation` from `kind`, each with no `selector`, and the person's form's line of its stream begins `stream work (from launch), label operation (from kind)`

#### Scenario: Each selector's values with their layer

- **WHEN** the unit test `selectors_values_with_their_layers` reads a managed selector of `match = { kind = "fix" }` with `stream = "work"` and `label = "operation"`, and a local one of that match with `stream = "personal"`
- **THEN** the configuration's values give `selectors[{ kind = "fix" }].stream` `personal` from `local` and `selectors[{ kind = "fix" }].label` `operation` from `managed`
