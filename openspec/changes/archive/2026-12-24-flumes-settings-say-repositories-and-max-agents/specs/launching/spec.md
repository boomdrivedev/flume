# Spec Delta

## MODIFIED Requirements

### Requirement: An agent's settings are resolved from eight layers at each start

At each start an agent's program, model, effort, mode, instructions
and own settings SHALL each come from the first of eight layers that
gives it: the launch's; the host's for the repository, for its kind,
then every kind; the host's for the kind, for the stream, for every
agent; the repository's, for a kind it does not declare, then every
kind; the kind's; flume's default. The host's four SHALL give no
program. In each, a stage's own SHALL come first, each setting taken
whole (32, 195, 197).

#### Scenario: Settings from four layers

- **WHEN** the host's pool has one account giving `CLAUDE_CONFIG_DIR = "~/.claude-work"`, the repository gives change@1's code stage `model = "opus"` without declaring it, and the launch gives verify `instructions`
- **THEN** construct's agent starts with `CLAUDE_CONFIG_DIR` under the host user's home from `account`, code's with the repository's model as well, and verify's with the launch's instructions (S44)

#### Scenario: A model for each kind

- **WHEN** the host gives `[kinds.change.agents] model = "opus"`, `[kinds.fix.agents] model = "sonnet"` and `[repositories."/r".kinds.fix.agents] model = "haiku"`
- **THEN** a change place's agents start with `opus` and a fix place's of `/s` with `sonnet`, each from `host-kind`, and a fix place's of `/r` with `haiku` from `host-repository` (32)

#### Scenario: A mode beside a model

- **WHEN** the host gives `[repositories."/r".kinds.fix.agents] mode = "edits"` and `[kinds.fix.agents] model = "sonnet"`, and the repositories `/r` and `/s` each give `[kinds.fix.agents] mode = "ask"` in their own file
- **THEN** a fix place's agent of `/r` starts in `edits` from `host-repository` with `sonnet` from `host-kind`, and one of `/s` in `ask` from `repository` (32, 162)

#### Scenario: A model for a stream and for every agent

- **WHEN** the host gives `[agents] model = "sonnet"`, `[agents.streams.work] model = "opus"` and `[kinds.fix.agents] model = "haiku"`, and the repository's file gives `[kinds.change.agents] model = "other"`
- **THEN** a change place's agents start with `opus` from `host-stream` in `work` and with `sonnet` from `host` in `default`, and a fix place's with `haiku` from `host-kind` in either (32, 143)

#### Scenario: A model for every kind of a repository

- **WHEN** the host gives `[repositories."/r".agents] model = "opus"` and `[kinds.fix.agents] model = "haiku"`, and the repository `/s`'s file gives `[agents] model = "sonnet"`
- **THEN** a fix's and a chore's agents in `/r` start with `opus` from `host-repository`, a fix's in `/s` with `haiku` from `host-kind`, and a chore's in `/s` with `sonnet` from `repository` (32)

### Requirement: A place keeps its address and its starts take its tables

A place SHALL keep the address its launch read. Its stream SHALL take
the host's selectors for that address at its launch, and its starts'
settings and its label the host's tables and selectors for it as the
configuration stands at each, a place held with no address taking its
folder's (8, 32, 143, 180).

#### Scenario: Its starts take the address's tables

- **WHEN** a place launched in a repository whose address is `acme/acme` starts its stage, the host giving `[repositories."acme/acme".kinds.chore.agents] model = "haiku"` and a selector of `match = { repository = "acme/acme", kind = "chore" }` with `label = "construction"`
- **THEN** its agent starts with the model `haiku` from `host-repository`, and the place's label is `construction` from `host-repository-kind` (32, 180)

#### Scenario: A place held with no address

- **WHEN** a place whose held record has no address, launched before flume kept one in a repository whose origin is now `git@github.com:acme/acme.git`, starts its stage, the host giving its folder's `[repositories."<folder>".kinds.chore.agents] model = "opus"` and `[repositories."acme/acme".kinds.chore.agents] model = "haiku"`
- **THEN** its agent starts with the model `opus` from `host-repository` (32)

#### Scenario: A launch over git

- **WHEN** a launch runs in a scratch clone whose origin is `git@github.com:acme/acme.git`, fetched from a bare remote on the host by `url.<bare>.insteadOf`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`
- **THEN** the place runs in `work` from `host-repository` and `flume status --json` gives its address `acme/acme` (56, 143)
