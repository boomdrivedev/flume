## MODIFIED Requirements

### Requirement: flume makes no version, tag or release

No script or workflow of the tree SHALL write a version, make a tag,
make a GitHub release or move a branch for a release by a command of
its own: timber's publish alone does. `cliff.toml` SHALL name no output
and hold no bump settings. `root:versions` SHALL fail naming a workflow
line that tags or releases and a `cliff.toml` that names an output
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).

#### Scenario: The workflow and git-cliff's file as they land

- **WHEN** `root:versions` reads `.github/workflows/` and `cliff.toml`
- **THEN** no line runs `git tag`, pushes a `refs/tags/` ref or the `release` branch, runs `gh release` or names `set-version`, and `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: A workflow that tags, and a changelog for git-cliff to write

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, a job of `ci.yml` the line `git tag "$TAG"`, and `cliff.toml`'s `[changelog]` the line `output = "CHANGELOG.md"`
- **THEN** `root:versions` fails over each copy, naming the file and the line

## ADDED Requirements

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone,
with one job, `publish`, granted `contents: write`, `id-token: write`
and `packages: write`, one run at a time and none cancelled. Its one
step SHALL be `boomdrivedev/timber-action@v1`, given
`vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no step SHALL run a
command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/release.yml`
- **THEN** it runs on a push to `main` and on no other event, its one job `publish` is granted the three permissions in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, and no line holds `run:`

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as
`https://github.com/boomdrivedev/flume/.github/workflows/release.yml@refs/heads/main`,
of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL
require a `provenance` claim of `main`. `root:release` SHALL fail naming
the file and each break, and the workflow that the listing names where
the tree holds no such file
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and `.github/workflows/release.yml`
- **THEN** it passes

#### Scenario: Another signer, or no acceptance

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one that lists `ci.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: No workflow at the signer's listing

- **WHEN** `root:release-cases` gives a copy of the tree with no `.github/workflows/release.yml`
- **THEN** `root:release` fails, naming `.github/workflows/release.yml`
