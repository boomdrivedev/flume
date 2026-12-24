## MODIFIED Requirements

### Requirement: A place's label

A place's label SHALL be the one the host's selectors give its
repository and kind, in the order that gives its stream, else its
kind's own, else none, with where it came from, read at each start; an
agent SHALL count toward the label it started under until it ends; a
label SHALL be one word of letters, digits, `-` and `_`; and flume's own
kinds SHALL declare none (180, C.2, C.7).

#### Scenario: Each source of a label

- **WHEN** the host's selectors give flume's `research` `label = "inception"` by `match = { kind = "research" }`, `label = "construction"` by `match = { repository = "/r", kind = "deploy" }` and `label = "planning"` by `match = { repository = "/s" }`, and the kind `deploy` that `/r`, `/s` and `/t` declare gives `label = "operation"`
- **THEN** a research place's label is `inception` from `host-kind`, a deploy place in `/r` is `construction` from `host-repository-kind`, one in `/s` is `planning` from `host-repository`, and one in `/t` is `operation` from `kind` (180, S85)

#### Scenario: A label changed between starts

- **WHEN** the host's selector of `match = { kind = "fix" }` is changed from `label = "construction"` to `label = "operation"` while a fix's code agent runs
- **THEN** that agent counts toward `construction` until it ends, and the fix's verify starts as `operation`'s (32, 180)

#### Scenario: flume's own kinds

- **WHEN** flume's own kinds are read
- **THEN** none declares a label (180)

#### Scenario: A label that is no word

- **WHEN** the unit test `selectors_out_of_their_form_are_refused` reads a managed layer whose selector of `match = { kind = "fix" }` gives `label = "two words"`
- **THEN** reading the configuration is refused naming the selector `{ kind = "fix" }` and its `label` (180)
