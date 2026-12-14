## ADDED Requirements

### Requirement: timber's policy declares flume as one component

`.config/timber.toml` SHALL declare one component, `flume`, with no
output, no projection and no build output, and the prefix `v`. Each
input that `nix/moon.yml` declares for `nix:build`, `plugins/**` and
`.claude-plugin/**` SHALL lie under a path of the component.
`root:release` SHALL fail naming the file and each break
(`a-version-belongs-to-a-declared-component@599ce9146994`,
`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`).

#### Scenario: The policy as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and the inputs that `nix/moon.yml` declares for `nix:build`, as `moon query tasks` gives them
- **THEN** it passes

#### Scenario: A policy that is not one component of no output

- **WHEN** `root:release-cases` gives, each in a copy of the tree, no `.config/timber.toml`, a second `[[component]]`, the component the name `cli`, `outputs = ["flume.tar.gz"]`, and `prefix = "flume-v"`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: Paths that leave out what a version is made from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the component's paths with `crates/**` left out, with `plugins/**` left out, and with `.claude-plugin/**` left out
- **THEN** `root:release` fails over each copy, naming the input of `nix:build` or the path that no path of the component holds

### Requirement: timber's policy gives flume's bump

`.config/timber.toml`'s `[version]` SHALL give
`features_always_bump_minor = true` and
`breaking_always_bump_major = false`, the bump that `cliff.toml`'s
`[bump]` gave: a feature bumps the minor version, and a breaking change
bumps the minor version while the major version is 0. `root:release`
SHALL fail naming each key that the table does not give so
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).

#### Scenario: The bump as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and `root:release` passes

#### Scenario: Another bump

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** `root:release` fails over each copy, naming `[version]` and the key

### Requirement: main reaches the last tag of flume's own release job

`HEAD` SHALL reach `v0.55.0`, the last tag that flume's own release job
made, on a release commit off `main`, so timber's first publish of flume
counts from it and claims no name that an older release holds.
`root:release` SHALL fail naming `v0.55.0` where `HEAD` does not reach
it, or where the checkout holds no such tag
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

#### Scenario: The history as it lands

- **WHEN** `root:release` reads the history of the tree's checkout
- **THEN** `HEAD` reaches `v0.55.0`, and `root:release` passes

#### Scenario: A history that does not reach the tag

- **WHEN** `root:release-cases` runs `root:release`'s script over a scratch repository whose `v0.55.0` names a commit off its `HEAD`, and over one that holds no `v0.55.0`
- **THEN** it fails over each, naming `v0.55.0`
