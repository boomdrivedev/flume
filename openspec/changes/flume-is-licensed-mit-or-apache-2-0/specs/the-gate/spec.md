## MODIFIED Requirements

### Requirement: The root project checks what spans the tree and reads no Markdown

The root project SHALL hold one check-fast task per check that spans
the tree: `format`, `lint` (the license of each crate the workspace's
build resolves), `toolchain`, `specs` and `changes` (`openspec validate
--strict` of the specs and the open changes) and `marketplace` (the
marketplace manifest and each plugin it lists); no task SHALL read a
Markdown file for its words or its form, a record's number among them
(core.21; record 0074).

#### Scenario: An open change that does not validate

- **WHEN** `root:changes` runs over an open change whose requirement has no scenario
- **THEN** it fails naming the change and the requirement

## ADDED Requirements

### Requirement: No dependency binds flume's license

`root:lint` SHALL read, by the cargo-deny `devenv.nix` pins, the license
of each crate that the workspace's build resolves, for every target and
every feature, against the list `deny.toml` holds, and SHALL fail naming
each crate with no license or with only licenses off the list. Each
license on the list SHALL leave flume free to be MIT OR Apache-2.0.
`root:lint` SHALL carry `check-static`, so each branch's gate runs it.

#### Scenario: The tree as it is

- **WHEN** `root:lint` runs over the tree
- **THEN** each crate's license, or one side of an OR in it, is on the list, and it passes

#### Scenario: A crate whose license is off the list

- **WHEN** `root:lint-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under GPL-3.0
- **THEN** cargo-deny fails naming the crate and GPL-3.0

#### Scenario: A crate with no license

- **WHEN** `root:lint-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate that names no license
- **THEN** cargo-deny fails naming the crate

#### Scenario: A crate that one side of an OR leaves free

- **WHEN** `root:lint-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under MIT OR GPL-3.0
- **THEN** cargo-deny passes

#### Scenario: A crate that only a feature or another platform takes

- **WHEN** `root:lint-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under LGPL-2.1 by a feature alone, and over one whose crate takes a crate under AGPL-3.0 for another platform alone
- **THEN** cargo-deny fails each, naming the license
