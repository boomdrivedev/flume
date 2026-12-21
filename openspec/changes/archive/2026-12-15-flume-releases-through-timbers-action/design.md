# Design

## Context

See proposal.md for why. `.config/timber.toml` declares flume as one
component of no output, and gives its bump and its prefix
(`flume-declares-what-timber-releases`). It names no signer: its
comments say that the signer of main's job, the acceptance of a version
and the installations come with that job.

timber-action v1 runs on a `workflow_dispatch`, which the cloud starts
to apply an environment, and on a `push` of the repository's default
branch, which it publishes and follows. It refuses any other event, and
a push of another branch or of a tag, before it downloads or runs
anything. On a push it installs timber, checks out the repository with
its tags, writes timber's settings, logs in to the registry with the
job's own token, and runs:

```console
timber publish <head> --branch <default branch> --drive <drive> --json
timber follow <version> --component <component> --branch <default branch> --drive <drive> --json
```

once for the publish, and once for each component that the publish gave
a version. Its inputs name the registry and the drive. Its README gives
main's publish job as one step, in a job granted `contents: write`,
`id-token: write` and `packages: write`, in the concurrency group
`timber-publish`, with `cancel-in-progress: false`.

The other tools of the family run the same publish in a job of their
own: crew's `release.yml` and Boomdrive's `publish.yml`, each by 35 to
50 lines of shell that install timber, write its settings and run the
publish and each follow. Each reads the drive and the registry from the
organization's variables `TIMBER_DRIVE` and `TIMBER_REGISTRY`, and its
policy lists its workflow as the signer `main`. Each other tool's chore
`<tool>-releases-through-timbers-action` makes the same move to the
action.

flume's component packs no output, so timber's build seam runs no moon
task for it, and the publish needs no tool beside timber.

## Goals / Non-Goals

**Goals:**

- Each landing on `main` is published by timber and followed, through
  the one step of timber's action, with no step of flume's own around it.
- timber's policy lists the job's identity as its signer `main`, so each
  claim that the job signs verifies under it.
- A check holds the workflow and the signer, so a rename of one without
  the other fails before it lands.

**Non-Goals:**

- An installation of flume, such as a GitHub release that follows a
  channel, and any channel's policy. The policy declares none, so
  `timber follow` moves nothing until a change declares one. An
  installation needs a credential, which is the person's to give.
- The registration of flume's repository with the drive, which a
  connected host makes
  (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@314bfa633e40`).

## Decisions

### 1. A workflow of its own, `release`, with one job `publish`

`.github/workflows/release.yml`, named `release`, runs on each push to
`main` and on no other event. Its one job, `publish`, runs on
`ubuntu-latest`.

- A job of `ci.yml` would run under that workflow's identity. `ci.yml`
  runs on each pull request too, and timber's listing of a signer names
  one workflow on one ref
  (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`). A
  workflow of its own keeps the signer's identity to the one job that
  publishes, and leaves `ci.yml` making no version, which `nix:test`
  holds of it.
- The name is crew's, `release.yml`. Boomdrive's is `publish.yml`, as
  the action's README names it. The chore's words name flume's release
  workflow, so the name is `release`.
- The workflow's own `permissions` are `contents: read`, so a job added
  later is granted nothing unless it names it.

### 2. One step, `boomdrivedev/timber-action@v1`

The job's one step is `uses: boomdrivedev/timber-action@v1`, as the
person said. `v1` is the action's major tag, at `233f1f4` with `v1.0.0`.
Boomdrive's publish job pins each third-party action by commit, since
its job holds the ID token. timber-action is the family's own, its name
and its owner kept
(`a-repository-that-holds-an-action-others-use-keeps-its-name@52da89f4b70d`),
and the person named the major tag.

The job has no checkout, no Nix, no proto, no login and no `run:` step.
The action does each of these
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

### 3. The registry and the drive are the organization's variables

`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The organization `boomdrivedev` holds
both for every repository, `ghcr.io/boomdrivedev/timber` and the
family's drive, and crew and Boomdrive read them so. The action's other
inputs keep their defaults: the signer `main`; the registry's login by
`github.actor` and the job's `GITHUB_TOKEN`; no credential, since the
policy declares no installation.

### 4. The job's permissions and its concurrency

- `contents: write` lets timber push each version's tag.
- `id-token: write` lets timber sign the publish and each move as `main`,
  and lets the cloud trade the token for a sync token of the drive's
  timber store
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  `publish` is the only job of the workflow granted it.
- `packages: write` lets the job's own token push to GitHub's registry
  (`the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`).
- The concurrency group `timber-publish`, with
  `cancel-in-progress: false`, runs one publish at a time, so each
  version is named from the one before it. Where GitHub replaces a
  pending run with a later push's, that publish names a version from
  every commit since the newest tag.

### 5. The policy's signer and acceptance

`.config/timber.toml` gains:

```toml
[signers.main]
workflow = "https://github.com/boomdrivedev/flume/.github/workflows/release.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["main"] }]
```

The listing is one workflow on one ref
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).
`main` signs the provenance of each version that it publishes and each
move that the policy makes, and a version is accepted on its provenance
by `main`. crew's policy lists its signer and its acceptance the same
way.

### 6. The checks

- `nix/tests/release.nix`, in `nix:test`, reads `release.yml` line by
  line, as `workflow.nix` reads `ci.yml`: the push to `main` alone, the
  one job `publish`, its three permissions, its concurrency, its one
  step with its two inputs, and no `run:` line.
- `check-release.sh`, in `root:release`, reads `[signers.main]` and
  `[acceptance]` from the policy's JSON. It fails naming the policy
  where the signer is not the listing of decision 5, where its kinds
  lack `provenance` or `promotion`, or where `[acceptance]` requires no
  `provenance` of `main`. It fails naming the workflow where the file
  that the listing names is not in the tree.
  `.github/workflows/release.yml` joins the inputs of `root:release` and
  `root:release-cases`.
- `check-release-cases.sh` copies `release.yml` into each case's tree
  beside the policy, and plants each break: no `[signers.main]`, the
  listing of `ci.yml`, the listing on `refs/heads/release`, the kinds
  without `promotion`, no `[acceptance]`, and no `release.yml`.

## Risks / Trade-offs

- [flume is not registered with the drive that `TIMBER_DRIVE` names] →
  The cloud refuses the sync token, and the publish fails with timber's
  words. A connected host registers flume, as it does each repository of
  its drives.
- [`v1` moves to a later release of the action] → The person chose the
  major tag. A release of the action that breaks the publish fails the
  job, and timber's words name the failure.
- [A push of `main` that sluice did not land] → timber refuses the head,
  and the job fails with its words
  (`publish-refuses-a-revision-that-has-not-landed@329d2bd44846`).

## Migration Plan

The workflow runs once it lands on `main`. The first push to `main`
after it is timber's first publish of flume, at the version that the
commits since `v0.55.0` that touch the component's paths call for. To
roll back, a change removes `release.yml` and the policy's signer; the
tags that the job made stay.
